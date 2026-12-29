# Profile recording status

The current Linux Rust build does not record or replay anti-bot challenge
answers, clearance cookies, or Turnstile tokens. The l2_cfsolve module is
present as a disabled boundary, and record compares the service output with
the local browser renderer without storing page bodies.

When a reviewed L2 implementation is added, its recording workflow must keep
the following properties.

1. Use a disposable profile and a dedicated test origin. Do not record
   credentials, session cookies, clearance cookies, CAPTCHA answers, tokens, or
   authorization headers.
2. Keep the outbound network and user-agent configuration explicit. A profile
   must never be reused across origins or users.
3. Store only a redacted metadata diff and a digest of the response body.
   Encrypt any approved operational metadata and apply a short retention
   period.
4. Validate the recorded result against the browser reference before enabling
   replay. A mismatch falls through to the next configured stage.
5. Treat an increased unsolved rate as a deployment signal. Disable replay and
   rotate the disposable profile through the normal operations process.
6. Do not use recorded material to evade access controls, solve CAPTCHA or
   Turnstile challenges, or inject challenge tokens.

The record subcommand currently produces a JSON diff report for the six local
fixtures. It is the supported way to verify output parity while the L2
boundary remains disabled.
