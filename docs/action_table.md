# Action Table

| action_id     | description                       | animation   | voice_key     | cooldown_ms | priority |
|---------------|-----------------------------------|-------------|---------------|-------------|----------|
| idle          | 가벼운 대기/숨쉬기               | idle.anim   | voices/idle   | 30000       | low      |
| walk          | 화면 내 목표 지점으로 이동       | walk.anim   | (optional)    | 0           | low      |
| greet         | 주기적 인사/반응                 | greet.anim  | voices/greet  | 60000       | medium   |
| chzzk_alert   | 치지직 제목 조건 미충족 시 반응  | react.anim  | voices/alert  | 120000      | high     |

## Notes
- `voice_key`는 실제 런타임에서 `voice_folder`로 대응.
- `cooldown_ms`는 동일 행동/음성의 과도한 반복 재생 방지에 사용.
