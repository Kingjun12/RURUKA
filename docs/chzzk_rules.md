# CHZZK Watcher Rules

## Detection Target
- 우선 URL: `chzzk.naver.com`
- 확인 데이터: 활성 탭 제목(title)

## Trigger Condition
1. 활성 창/탭이 CHZZK 도메인일 것
2. 탭 제목에 `루루카` 문자열이 **없을 것**
3. `chzzk_alert` 쿨다운이 끝난 상태일 것

## On Trigger
- 화면 효과 프리셋 실행 (예: 캐릭터 깜빡임, 강조 모션)
- `chzzk_alert` 음성 재생
- 쿨다운 타이머 갱신

## Fallback Strategy
- A안: 브라우저 디버그 프로토콜(정확도 우선)
- B안: 활성 창 제목 스캔(간편, 정확도 낮음)

## Safety
- 최소 권한 원칙 적용
- 감시 주기 기본값 1000ms (필요 시 조정)
