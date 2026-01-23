const API_BASE = import.meta.env.VITE_API_BASE || 'http://localhost:8080';

export async function fetchState() {
  const response = await fetch(`${API_BASE}/api/state`);
  if (!response.ok) {
    throw new Error(`Failed to fetch state: ${response.status}`);
  }
  return response.json();
}

export async function postControl(endpoint: string, body?: Record<string, unknown>) {
  const response = await fetch(`${API_BASE}/api/control/${endpoint}`, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
    },
    body: body ? JSON.stringify(body) : undefined,
  });
  if (!response.ok) {
    const text = await response.text();
    throw new Error(text || `Failed to ${endpoint}`);
  }
  return response.text();
}

export async function pauseBot() {
  return postControl('pause');
}

export async function resumeBot() {
  return postControl('resume');
}

export async function killBot() {
  return postControl('kill');
}

export async function updateRuntime(patch: {
  max_open_positions?: number;
  dry_run?: boolean;
  live_trading_enabled?: boolean;
}) {
  return postControl('runtime', patch);
}

export async function updateHolding(patch: {
  enabled?: boolean;
  min_usdt?: number;
  policy?: string;
}) {
  return postControl('holding', patch);
}

export async function adoptPosition(symbol: string, place_oco?: boolean) {
  return postControl('adopt', { symbol, place_oco });
}

export async function closePosition(symbol: string) {
  return postControl('close', { symbol });
}

export async function forgetPosition(symbol: string) {
  return postControl('forget', { symbol });
}

export async function triggerReconcile() {
  return postControl('reconcile');
}

export async function triggerPanic(mode: 'cancel' | 'flatten', include_manual?: boolean) {
  return postControl('panic', { mode, include_manual });
}

export function getWebSocketUrl() {
  const base = API_BASE.replace(/^http/, 'ws');
  return `${base}/ws/state`;
}
