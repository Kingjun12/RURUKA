# 루루카/버튜버 오버레이 에이전트 워크플로우 (Windows)

## 1) 목표
- Windows에서 **항상 켜져 있는** 경량 오버레이 앱
- 투명 배경 위에 캐릭터(도트/2D/3D)가 화면을 돌아다니며 행동
- 행동에 따라 애니메이션/음성 재생
- 치지직 탭 제목 감시 후 조건 미충족 시 프리셋 반응 실행
- 저사양 환경에서도 안정적으로 동작하도록 메모리/CPU 최적화

---

## 2) 기술 선택 가이드
### 권장: Rust 기반
- UI/윈도우: `winit` + Win32 API 스타일 확장 (투명, 항상 위, 클릭-스루)
- 렌더: `wgpu` 또는 경량 2D 렌더러
- 오디오: `rodio`/`cpal`
- 장점: 낮은 메모리 사용량, 예측 가능한 성능

### 대안: C# 기반
- `WPF/WinUI + Skia/DirectX` 조합 권장
- Unity는 빠른 프로토타입에는 좋지만 상시 오버레이 메모리 비용이 큼

---

## 3) 확장 가능한 아키텍처
앱을 아래 5개 모듈로 분리:
1. `overlay-runtime`  
   - 투명 창, 멀티 모니터 좌표, top-most, 클릭-스루
2. `avatar-runtime`  
   - 도트(스프라이트), 2D(Live2D/Spine), 3D(VRM/glTF) 로딩/재생
3. `behavior-engine`  
   - 상태 머신 + 랜덤 행동 + 트리거 반응
4. `audio-engine`  
   - 행동별 음성 매핑, 재생 큐, 중복 제한
5. `watcher-chzzk`  
   - 치지직 URL/탭 제목 감시 후 이벤트 발행

모듈 간 통신은 이벤트 버스(`mpsc` 또는 `tokio::broadcast`) 사용.

---

## 4) "MD 기반" 설정 운영 방식
요청하신 대로, 기획/운영을 **Markdown + 설정 파일**로 분리해서 관리합니다.

### 4-1. 문서 파일(기획/규칙)
- `docs/character_profile.md` : 캐릭터 소개, 행동 컨셉, 트리거 정책
- `docs/action_table.md` : 행동 ID, 설명, 음성 키, 우선순위
- `docs/chzzk_rules.md` : 치지직 제목 감지 규칙, 예외/쿨다운 정책

### 4-2. 실행 파일(실제 로딩)
- `config/app.toml` : 전역 옵션 (FPS, 클릭-스루, 감시 주기)
- `config/characters/<character_id>/character.toml` : 캐릭터별 설정
- `config/characters/<character_id>/actions.toml` : 행동별 애니메이션/음성 매핑

> 원칙: MD는 사람이 읽고 수정하기 쉽게, TOML/JSON은 런타임 파싱용으로 유지.

---

## 5) 멀티 버튜버 확장 구조 (핵심)
다른 버튜버로 쉽게 확장하려면 캐릭터별 폴더를 독립 구성:

```text
assets/
  characters/
    ruruka/
      avatar/
        dot/...
        model2d/...
        model3d/...
      voices/
        idle/
          idle_01.wav
          idle_02.wav
        greet/
          greet_01.wav
        alert/
          alert_01.wav
      animations/
        idle.anim
        walk.anim
        react.anim
    another_vtuber/
      ... (동일 구조)
```

### 규칙
- `voices/<action_name>/` 폴더에 행동별 음성 파일을 저장
- 파일명은 자유롭게 두되, `actions.toml`에서 명시적으로 매핑
- 행동 추가 시 폴더 + 매핑만 추가하면 코드 수정 최소화

---

## 6) 행동별 음성 매핑 예시 (실사용)
`config/characters/ruruka/actions.toml`

```toml
[[actions]]
id = "idle"
animation = "idle.anim"
voice_folder = "voices/idle"
voice_files = ["idle_01.wav", "idle_02.wav"]
voice_cooldown_ms = 30000

[[actions]]
id = "chzzk_alert"
animation = "react.anim"
voice_folder = "voices/alert"
voice_files = ["alert_01.wav"]
voice_cooldown_ms = 120000
```

동작 방식:
- 행동 트리거 시 `voice_folder + voice_files` 목록에서 랜덤 선택
- 최근 재생 이력 기반으로 동일 파일 연속 재생 회피
- 쿨다운 시간 내에는 음성 재생 스킵

---

## 7) 2D/3D 아바타 지원 전략
`character.toml`에서 아바타 타입을 선언:

```toml
character_id = "ruruka"
avatar_type = "dot" # dot | model2d | model3d
avatar_path = "assets/characters/ruruka/avatar/model3d/ruruka.vrm"
```

### 런타임 처리
- `dot`    : 스프라이트 시트 애니메이션
- `model2d`: Live2D/Spine 런타임 바인딩
- `model3d`: VRM/glTF 로더 + 간단 루프 애니메이션

> 동일한 `behavior-engine` 이벤트를 공유해, 아바타 타입만 바뀌어도 행동 시스템은 재사용 가능하게 설계.

---

## 8) 사용자 크기 조절(특히 2D/3D 필수)
요청사항 반영: 사용자가 임의로 작게 줄일 수 있어야 함.

`app.toml` 예시:

```toml
[avatar_scale]
min = 0.10
max = 2.50
default = 0.45
step = 0.05
```

필수 UX:
- 트레이 메뉴/단축키로 크기 +/-
- 캐릭터별 개별 배율 저장 (`scale_per_character = true`)
- 2D/3D 모두 동일한 스케일 인터페이스 제공
- DPI 스케일과 곱연산하여 실제 렌더 크기 결정

---

## 9) 치지직 감시 로직
1. 활성 탭/창이 `chzzk.naver.com`인지 확인
2. 탭 제목 문자열 수집
3. 제목에 `루루카` 미포함 시 `chzzk_alert` 이벤트 발행
4. 이벤트 수신 시
   - 프리셋 화면 효과 실행
   - `actions.toml`의 `chzzk_alert` 음성 재생
   - 중복 방지 쿨다운 적용

감시 방식 우선순위:
- A안: 브라우저 확장/디버그 프로토콜 (정확도 높음)
- B안: 활성 창 제목 스캔 (간편하지만 오탐 가능)

---

## 10) 성능 예산 (상시 실행 기준)
- Idle CPU: 1~2% 이내 목표
- 메모리: 60~150MB 범위 (2D/3D 에셋 크기에 따라 상한 조정)
- 렌더 프레임: 기본 30 FPS, 유휴 시 10~15 FPS로 다운시프트

최적화 체크리스트:
- 음성/애니메이션 프리로드는 "현재 캐릭터"만
- 3D 텍스처 해상도 단계별 로딩(LOD)
- 이벤트 폴링 주기 백오프
- 핫패스 할당 최소화(버퍼 재사용)

---

## 11) 구현 순서 (실행 플랜)
### Phase 1 (MVP)
1. 투명 오버레이 + 도트 캐릭터 이동
2. 행동 3개(`idle`, `walk`, `react`) + 음성 1개씩
3. 치지직 제목 감지 + alert 트리거

### Phase 2 (확장)
4. 캐릭터 폴더 스캔 기반 멀티 버튜버 로딩
5. `actions.toml` 기반 행동/음성 동적 매핑
6. 사용자 크기 조절 UI(2D/3D 공통)

### Phase 3 (고도화)
7. 2D/3D 런타임 통합
8. 성능 계측 대시보드(메모리/CPU/FPS)
9. 오류 복구(오디오 장치/감시 실패 재시도)

---

## 12) 결론
가능합니다.  
핵심은 **(1) 캐릭터 폴더 표준화**, **(2) 행동별 음성 폴더+파일 매핑**, **(3) 2D/3D 공통 스케일 인터페이스** 입니다.  
이 3가지를 먼저 고정하면 루루카뿐 아니라 다른 버튜버로도 매우 쉽게 확장할 수 있습니다.


---

## 13) 바로 실행 가능한 초기 파일 세트
아래 파일들을 기본 템플릿으로 저장해두면, 코드 구현 전에 운영 규칙/데이터를 먼저 확정할 수 있습니다.

- `docs/character_profile.md`
- `docs/action_table.md`
- `docs/chzzk_rules.md`
- `config/app.toml`
- `config/characters/ruruka/character.toml`
- `config/characters/ruruka/actions.toml`
- `assets/characters/ruruka/README.md`

이 구조를 기준으로 캐릭터를 추가할 때는 `ruruka` 폴더를 복사해 `character_id`만 바꾸고,
행동별 `voice_folder`/`voice_files`를 채우면 코드 수정 없이 확장이 가능하도록 설계합니다.
