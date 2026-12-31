//! In-page aria snapshot for engines without an accessibility-tree API (BiDi).

pub const ARIA_SNAPSHOT: &str = r#"(() => {
  const SKIP = new Set(['SCRIPT','STYLE','NOSCRIPT','TEMPLATE','META','LINK','HEAD','TITLE','BASE']);
  const ROLES = {
    MAIN:'main',NAV:'navigation',ASIDE:'complementary',ARTICLE:'article',SECTION:'region',FORM:'form',
    HEADER:'banner',FOOTER:'contentinfo',H1:'heading',H2:'heading',H3:'heading',H4:'heading',H5:'heading',
    H6:'heading',P:'paragraph',A:'link',BUTTON:'button',TEXTAREA:'textbox',SELECT:'combobox',IMG:'img',
    UL:'list',OL:'list',LI:'listitem',TABLE:'table',TR:'row',TD:'cell',TH:'columnheader',HR:'separator',
    DIALOG:'dialog',
  };
  const TEXT_ROLES = new Set(['paragraph','code','blockquote','caption']);
  const clean = value => (value || '').replace(/\s+/g, ' ').trim();
  const hidden = element => {
    if (element.getAttribute('aria-hidden') === 'true') return true;
    const style = getComputedStyle(element);
    return style.display === 'none' || style.visibility === 'hidden';
  };
  const roleOf = element => {
    const explicit = element.getAttribute('role');
    if (explicit) return explicit.trim().split(/\s+/)[0];
    if (element.tagName === 'INPUT') {
      const type = (element.getAttribute('type') || 'text').toLowerCase();
      if (type === 'hidden') return '';
      if (['button','submit','reset'].includes(type)) return 'button';
      if (type === 'checkbox') return 'checkbox';
      if (type === 'radio') return 'radio';
      return 'textbox';
    }
    return ROLES[element.tagName] || '';
  };
  const nameOf = (element, role) => {
    const aria = element.getAttribute('aria-label');
    if (aria && clean(aria)) return clean(aria);
    const labelledby = element.getAttribute('aria-labelledby');
    if (labelledby) {
      const text = clean(labelledby.split(/\s+/).map(id => {
        const node = document.getElementById(id);
        return node ? node.innerText : '';
      }).join(' '));
      if (text) return text;
    }
    if (element.tagName === 'IMG') return clean(element.getAttribute('alt'));
    if (role === 'link' || role === 'button' || role === 'heading') return clean(element.innerText);
    return '';
  };
  const attrsOf = element => {
    let out = '';
    const level = element.getAttribute('aria-level')
      || (/^H[1-6]$/.test(element.tagName) ? element.tagName.slice(1) : null);
    if (level) out += ' [level=' + level + ']';
    const checked = element.getAttribute('aria-checked')
      || (element.tagName === 'INPUT' && element.checked ? 'true' : null);
    if (checked === 'true') out += ' [checked]';
    else if (checked === 'mixed') out += ' [checked=mixed]';
    if (element.disabled) out += ' [disabled]';
    if (element.getAttribute('aria-expanded') === 'true') out += ' [expanded]';
    if (element.getAttribute('aria-pressed') === 'true') out += ' [pressed]';
    else if (element.getAttribute('aria-pressed') === 'mixed') out += ' [pressed=mixed]';
    return out;
  };
  const esc = value => value.replace(/\\/g, '\\\\').replace(/"/g, '\\"').replace(/\n/g, ' ');
  const lines = [];
  const render = (element, depth) => {
    if (SKIP.has(element.tagName) || hidden(element)) return;
    const role = roleOf(element);
    if (!role) {
      for (const child of element.childNodes) {
        if (child.nodeType === 3) {
          const text = clean(child.textContent);
          if (text) lines.push('  '.repeat(depth) + '- text: ' + text);
        } else if (child.nodeType === 1) {
          render(child, depth);
        }
      }
      return;
    }
    const textParts = [];
    const elementChildren = [];
    const collect = node => {
      for (const child of node.childNodes) {
        if (child.nodeType === 3) {
          const text = clean(child.textContent);
          if (text) textParts.push(text);
        } else if (child.nodeType === 1) {
          if (SKIP.has(child.tagName) || hidden(child)) continue;
          if (!roleOf(child)) collect(child);
          else elementChildren.push(child);
        }
      }
    };
    collect(element);
    const name = nameOf(element, role);
    const text = textParts.join(' ');
    const indent = '  '.repeat(depth);
    const quoted = name ? ' "' + esc(name) + '"' : '';
    const head = '- ' + role + quoted + attrsOf(element);
    if (!elementChildren.length) {
      if (!name) {
        let leafText = text;
        if (!leafText && (element.tagName === 'INPUT' || element.tagName === 'TEXTAREA') && typeof element.value === 'string') leafText = clean(element.value);
        if (!leafText) {
          if (!TEXT_ROLES.has(role)) lines.push(indent + head);
          return;
        }
        lines.push(indent + '- ' + role + ': ' + leafText);
        return;
      }
      if (role === 'link') {
        const href = element.getAttribute('href');
        if (href !== null) {
          lines.push(indent + head + ':');
          lines.push(indent + '  - /url: "' + esc(href) + '"');
          return;
        }
      }
      lines.push(indent + head);
      return;
    }
    lines.push(indent + head + ':');
    if (!name && text) lines.push(indent + '  - text: ' + text);
    for (const child of elementChildren) render(child, depth + 1);
  };
  if (document.body) render(document.body, 0);
  return lines.join('\n');
})()"#;
