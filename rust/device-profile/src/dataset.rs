//! Static BrowserForge/Camoufox fingerprint network and deterministic sampling.
//!
//! The network is a Bayesian network whose conditional probability tables
//! encode which OS ships with which GPU, which screen follows which OS/GPU,
//! which locale/font set belongs to which platform, and the WebGL parameter
//! sampling table of each GPU. Sampling the network top-down guarantees every
//! field of one profile comes from a combination that exists in the data, so
//! fields can never be cross-assembled across OSes or GPU families.

use std::collections::BTreeMap;
use std::io::Read;
use std::sync::OnceLock;

use flate2::read::GzDecoder;
use serde_json::Value;

const DATASET_GZ: &[u8] = include_bytes!("../data/browserforge.json.gz");

#[derive(Debug, Clone)]
pub enum Cpt {
    Leaf { values: Vec<u32>, probs: Vec<f64> },
    Cond(Vec<(u32, Cpt)>),
}

impl Cpt {
    fn from_json(value: &Value) -> Option<Cpt> {
        let obj = value.as_object()?;
        if let (Some(v), Some(p)) = (obj.get("v"), obj.get("p")) {
            let values = v
                .as_array()?
                .iter()
                .filter_map(|x| x.as_u64().map(|n| n as u32))
                .collect::<Vec<_>>();
            let probs = p
                .as_array()?
                .iter()
                .filter_map(|x| x.as_f64())
                .collect::<Vec<_>>();
            if values.len() != probs.len() || values.is_empty() {
                return None;
            }
            return Some(Cpt::Leaf { values, probs });
        }
        let d = obj.get("d")?.as_object()?;
        let mut children = Vec::with_capacity(d.len());
        for (key, child) in d {
            let index: u32 = key.parse().ok()?;
            children.push((index, Cpt::from_json(child)?));
        }
        children.sort_by_key(|(index, _)| *index);
        Some(Cpt::Cond(children))
    }

    fn lookup(&self, parents: &[u32]) -> Option<&Cpt> {
        if let Cpt::Leaf { .. } = self {
            return Some(self);
        }
        let mut node = self;
        for index in parents {
            match node {
                Cpt::Leaf { .. } => return Some(node),
                Cpt::Cond(children) => {
                    let (_, next) = children.iter().find(|(key, _)| key == index)?;
                    node = next;
                }
            }
        }
        Some(node)
    }
}

#[derive(Debug, Clone)]
pub enum NodeValues {
    Text(Vec<String>),
    WebGl(Vec<Option<WebGlData>>),
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct WebGlData {
    pub vendor: String,
    pub renderer: String,
    pub version: String,
    pub extensions: Vec<String>,
    pub params: BTreeMap<String, Value>,
}

#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub parents: Vec<String>,
    pub values: NodeValues,
    pub cpt: Cpt,
}

impl Node {
    pub fn text(&self, index: u32) -> Option<&str> {
        match &self.values {
            NodeValues::Text(values) => values.get(index as usize).map(String::as_str),
            NodeValues::WebGl(_) => None,
        }
    }

    pub fn webgl(&self, index: u32) -> Option<&WebGlData> {
        match &self.values {
            NodeValues::WebGl(values) => values.get(index as usize).and_then(Option::as_ref),
            NodeValues::Text(_) => None,
        }
    }
}

pub struct Dataset {
    nodes: BTreeMap<String, Node>,
    order: Vec<String>,
    ua_allowed: Vec<usize>,
    ua_prior: Vec<(usize, f64)>,
}

static DATASET: OnceLock<Dataset> = OnceLock::new();

pub fn dataset() -> &'static Dataset {
    DATASET.get_or_init(|| Dataset::load().expect("embedded browserforge dataset is valid"))
}

impl Dataset {
    fn load() -> Result<Dataset, String> {
        let mut json = String::new();
        GzDecoder::new(DATASET_GZ)
            .read_to_string(&mut json)
            .map_err(|e| format!("dataset decompress failed: {e}"))?;
        let root: Value = serde_json::from_str(&json).map_err(|e| format!("dataset json: {e}"))?;
        let ua_allowed = root
            .get("chrome_desktop_user_agents")
            .and_then(Value::as_array)
            .map(|list| {
                list.iter()
                    .filter_map(|x| x.as_u64().map(|n| n as usize))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let raw_nodes = root
            .get("nodes")
            .and_then(Value::as_object)
            .ok_or_else(|| "dataset missing nodes".to_string())?;

        let mut nodes = BTreeMap::new();
        for (name, raw) in raw_nodes {
            let parents = raw
                .get("parents")
                .and_then(Value::as_array)
                .map(|list| {
                    list.iter()
                        .filter_map(|x| x.as_str().map(str::to_string))
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default();
            let raw_values = raw
                .get("values")
                .and_then(Value::as_array)
                .ok_or_else(|| format!("node {name} missing values"))?;
            let values = if name == "webgl" {
                NodeValues::WebGl(
                    raw_values
                        .iter()
                        .map(|v| {
                            if v.is_null() {
                                None
                            } else {
                                serde_json::from_value::<WebGlData>(v.clone()).ok()
                            }
                        })
                        .collect(),
                )
            } else {
                NodeValues::Text(
                    raw_values
                        .iter()
                        .map(|v| match v {
                            Value::String(s) => s.clone(),
                            other => other.to_string(),
                        })
                        .collect(),
                )
            };
            let cpt = raw
                .get("cpt")
                .and_then(Cpt::from_json)
                .ok_or_else(|| format!("node {name} has no usable cpt"))?;
            nodes.insert(
                name.clone(),
                Node {
                    name: name.clone(),
                    parents,
                    values,
                    cpt,
                },
            );
        }

        let mut order = Vec::new();
        let mut remaining = nodes.keys().cloned().collect::<Vec<_>>();
        while !remaining.is_empty() {
            let before = remaining.len();
            remaining.retain(|name| {
                let node = &nodes[name];
                if node.parents.iter().all(|p| order.contains(p)) {
                    order.push(name.clone());
                    false
                } else {
                    true
                }
            });
            if remaining.len() == before {
                // Nodes whose parents are outside the embedded subset are sampled
                // as roots: the dataset conversion keeps the full parent closure,
                // so this only triggers on a malformed dataset.
                return Err(format!("dataset nodes have a dependency cycle: {remaining:?}"));
            }
        }

        let ua = &nodes["userAgent"];
        let ua_prior = match &ua.cpt {
            Cpt::Leaf { values, probs } => values
                .iter()
                .zip(probs.iter())
                .map(|(v, p)| (*v as usize, *p))
                .collect::<Vec<_>>(),
            _ => return Err("userAgent node must be a root node".to_string()),
        };

        Ok(Dataset {
            nodes,
            order,
            ua_allowed,
            ua_prior,
        })
    }

    pub fn node(&self, name: &str) -> Option<&Node> {
        self.nodes.get(name)
    }

    pub fn ua_candidates(&self, os: Option<&str>) -> Vec<(usize, f64)> {
        let ua = self.node("userAgent");
        let mut out = Vec::new();
        for (index, prob) in &self.ua_prior {
            if !self.ua_allowed.contains(index) {
                continue;
            }
            if let Some(want) = os {
                let value = ua.and_then(|n| n.text(*index as u32)).unwrap_or("");
                if os_of_user_agent(value) != want {
                    continue;
                }
            }
            out.push((*index, *prob));
        }
        out
    }

    /// Sample the whole network top-down. `ua_index` pins the user agent node
    /// (chosen by the caller from `ua_candidates`); every other node is drawn
    /// from its conditional table given its already-sampled parents.
    pub fn sample<R: FnMut() -> f64>(&self, mut rng: R, ua_index: usize) -> BTreeMap<String, u32> {
        let mut sampled: BTreeMap<String, u32> = BTreeMap::new();
        for name in &self.order {
            if name == "userAgent" {
                sampled.insert(name.clone(), ua_index as u32);
                continue;
            }
            let node = &self.nodes[name];
            if !node.parents.iter().all(|p| sampled.contains_key(p)) {
                continue;
            }
            let parent_indices = node
                .parents
                .iter()
                .map(|p| sampled[p])
                .collect::<Vec<_>>();
            let leaf = node.cpt.lookup(&parent_indices);
            let drawn = match leaf {
                Some(Cpt::Leaf { values, probs }) => weighted_pick(values, probs, &mut rng),
                _ => 0,
            };
            sampled.insert(name.clone(), drawn);
        }
        sampled
    }
}

pub fn weighted_pick<R: FnMut() -> f64>(values: &[u32], probs: &[f64], rng: &mut R) -> u32 {
    let total: f64 = probs.iter().filter(|p| **p > 0.0).sum();
    if total <= 0.0 {
        return values.first().copied().unwrap_or(0);
    }
    let mut roll = rng() * total;
    let mut last = values[0];
    for (value, prob) in values.iter().zip(probs.iter()) {
        if *prob <= 0.0 {
            continue;
        }
        last = *value;
        roll -= *prob;
        if roll <= 0.0 {
            return *value;
        }
    }
    last
}

pub fn os_of_user_agent(ua: &str) -> &'static str {
    if ua.contains("Windows NT") {
        "windows"
    } else if ua.contains("Macintosh") || ua.contains("Mac OS X") {
        "macos"
    } else {
        "linux"
    }
}
