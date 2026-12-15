// 서버에 닿는지 확인한 뒤 서비스로 넘어간다. 안 되면 안내와 "다시 시도"를 보여 준다
const SERVICE_URL = 'https://erd-hub.kro.kr';
const TIMEOUT_MS = 8000;

const title = document.getElementById('title');
const message = document.getElementById('message');
const retry = document.getElementById('retry');
let checking = false;

async function connect() {
  if (checking) return;
  checking = true;
  title.textContent = 'ERDHub에 연결하는 중…';
  message.textContent = '잠시만 기다려 주세요.';
  retry.hidden = true;
  try {
    await fetch(SERVICE_URL, { mode: 'no-cors', cache: 'no-store', signal: AbortSignal.timeout(TIMEOUT_MS) });
    location.replace(SERVICE_URL);
  } catch {
    title.textContent = 'ERDHub에 연결할 수 없습니다';
    message.textContent = '인터넷 연결을 확인한 뒤 다시 시도해 주세요. 연결이 돌아오면 자동으로 다시 시도합니다.';
    retry.hidden = false;
    checking = false;
  }
}

retry.addEventListener('click', connect);
window.addEventListener('online', connect);
connect();
