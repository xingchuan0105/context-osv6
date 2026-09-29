-- Reverse 0097: drop the feedback inbox.

SELECT set_config('app.current_role', 'super_admin', true);

DROP TABLE IF EXISTS user_feedback;
