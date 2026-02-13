# RURUKA Overlay Core Prototype (Rust)

이 저장소는 **Rust**로 작성된 설정 기반 VTuber 오버레이 코어 프로토타입입니다.

## Run
```bash
cargo run -- --character ruruka --ticks 5
```

## What works now
- `config/*.toml` 로딩
- 행동(`idle/walk/greet/chzzk_alert`) 이벤트 루프
- 행동별 음성 파일 선택(`voice_folder` + `voice_files`)
- 치지직 제목 키워드(`루루카`) 미포함 시 alert 트리거
- 스케일 조절(min/max/step)

## Config files
- `config/app.toml`
- `config/characters/ruruka/character.toml`
- `config/characters/ruruka/actions.toml`

## Notes
- 현재는 코어 런타임(콘솔) 프로토타입이며, 실제 Windows 투명 오버레이 렌더러는 다음 단계에서 `winit + wgpu + Win32`로 붙이면 됩니다.
