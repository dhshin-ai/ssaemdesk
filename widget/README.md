# 쌤데스크 윈도우 위젯판

웹 버전(https://dhshin-ai.github.io/ssaemdesk/)을 바탕화면 위젯으로 감싼 Tauri 2 앱.

- 테두리 없는 투명 창, 📌 버튼으로 일반 / 항상 위 / 바탕화면 고정
- 창 위치·크기 기억, 컴퓨터 켤 때 자동 실행(설정에서 선택)
- 폰트(Galmuri, OFL) 내장이라 인터넷 없이도 그대로 보임
- 데이터는 위젯 안에만 저장. 웹 버전에서 옮길 땐 백업 코드 사용

## 설치 파일 만들기
`widget/` 안의 파일을 고쳐서 main에 올리면 GitHub Actions가 윈도우 설치 파일(.exe)을 만든다.
끝나면 공개 다운로드 주소가 자동으로 새 파일로 바뀐다:
https://github.com/dhshin-ai/ssaemdesk/releases/latest/download/ssaemdesk-widget-setup.exe
버전을 올릴 땐 src-tauri/tauri.conf.json 의 "version" 을 바꾼다.
