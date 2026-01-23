import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useEffect, useRef, useCallback } from 'react';
import type { AppState } from '../types';
import { fetchState, getWebSocketUrl } from '../utils/api';

export function useAppState() {
  const queryClient = useQueryClient();
  const wsRef = useRef<WebSocket | null>(null);
  const reconnectTimeoutRef = useRef<number | null>(null);

  const query = useQuery<AppState>({
    queryKey: ['appState'],
    queryFn: fetchState,
    refetchInterval: 5000,
    staleTime: 1000,
  });

  const connectWebSocket = useCallback(() => {
    if (wsRef.current?.readyState === WebSocket.OPEN) return;

    const ws = new WebSocket(getWebSocketUrl());

    ws.onopen = () => {
      console.log('[WS] Connected');
    };

    ws.onmessage = (event) => {
      try {
        const data = JSON.parse(event.data) as AppState;
        queryClient.setQueryData(['appState'], data);
      } catch (e) {
        console.error('[WS] Failed to parse message:', e);
      }
    };

    ws.onclose = () => {
      console.log('[WS] Disconnected, reconnecting in 2s...');
      wsRef.current = null;
      reconnectTimeoutRef.current = window.setTimeout(() => {
        connectWebSocket();
      }, 2000);
    };

    ws.onerror = (error) => {
      console.error('[WS] Error:', error);
    };

    wsRef.current = ws;
  }, [queryClient]);

  useEffect(() => {
    connectWebSocket();

    return () => {
      if (reconnectTimeoutRef.current) {
        clearTimeout(reconnectTimeoutRef.current);
      }
      if (wsRef.current) {
        wsRef.current.close();
      }
    };
  }, [connectWebSocket]);

  return {
    ...query,
    isConnected: wsRef.current?.readyState === WebSocket.OPEN,
  };
}

export function useMarket(symbol: string) {
  const { data } = useAppState();
  return data?.markets[symbol];
}

export function usePositions() {
  const { data } = useAppState();
  return data?.positions ?? [];
}

export function useRuntime() {
  const { data } = useAppState();
  return data?.runtime;
}

export function useAccount() {
  const { data } = useAppState();
  return data?.account;
}

export function useDiagnostics() {
  const { data } = useAppState();
  return data?.diagnostics;
}

export function useExposure() {
  const { data } = useAppState();
  return data?.exposure_summary;
}
