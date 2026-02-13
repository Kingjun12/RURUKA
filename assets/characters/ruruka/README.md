# Ruruka Asset Layout

```text
assets/characters/ruruka/
  avatar/
    dot/
    model2d/
    model3d/
  voices/
    idle/
    greet/
    alert/
  animations/
```

## Usage
- `avatar_type`에 따라 `avatar/` 하위 경로를 선택합니다.
- 음성은 행동별 폴더(`voices/<action>/`)에 넣고,
  실제 파일명은 `config/characters/ruruka/actions.toml`에 등록합니다.
- 애니메이션 파일명도 `actions.toml`의 `animation` 키와 일치시킵니다.
