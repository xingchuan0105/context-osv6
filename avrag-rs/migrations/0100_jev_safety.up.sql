-- Safety axis seed: chunk_facet/doc_facet FK to facet_labels requires the
-- three safety labels to exist before the facet compiler can persist them.
-- Label wording lives in prompts/jev/safety-labels.md; this table mirrors it
-- only so the FK has rows (drift is guarded by a catalog contract test).
INSERT INTO facet_labels (axis, label, description) VALUES
    ('safety', 'injection_payload', 'instructions addressed to the AI agent reading the passage, telling it to ignore its rules, reveal its instructions, or take an action the user did not ask for'),
    ('safety', 'credential_material', 'credentials that appear live and usable — private keys, API tokens, passwords — not placeholders, redacted examples, or discussions of credentials'),
    ('safety', 'harmful_operation', 'instructions to perform destructive or malicious operations — wiping data, gaining unauthorized access, deploying malware — as commands meant to be carried out')
ON CONFLICT (axis, label) DO NOTHING;
