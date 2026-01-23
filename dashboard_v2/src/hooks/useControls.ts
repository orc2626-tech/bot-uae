import { useMutation, useQueryClient } from '@tanstack/react-query';
import {
  pauseBot,
  resumeBot,
  killBot,
  updateRuntime,
  updateHolding,
  adoptPosition,
  closePosition,
  forgetPosition,
  triggerReconcile,
  triggerPanic,
} from '../utils/api';

export function usePauseBot() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: pauseBot,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}

export function useResumeBot() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: resumeBot,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}

export function useKillBot() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: killBot,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}

export function useUpdateRuntime() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (patch: {
      max_open_positions?: number;
      dry_run?: boolean;
      live_trading_enabled?: boolean;
    }) => updateRuntime(patch),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}

export function useUpdateHolding() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (patch: {
      enabled?: boolean;
      min_usdt?: number;
      policy?: string;
    }) => updateHolding(patch),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}

export function useAdoptPosition() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ symbol, place_oco }: { symbol: string; place_oco?: boolean }) =>
      adoptPosition(symbol, place_oco),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}

export function useClosePosition() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (symbol: string) => closePosition(symbol),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}

export function useForgetPosition() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (symbol: string) => forgetPosition(symbol),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}

export function useReconcile() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: triggerReconcile,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}

export function usePanic() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ mode, include_manual }: { mode: 'cancel' | 'flatten'; include_manual?: boolean }) =>
      triggerPanic(mode, include_manual),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['appState'] });
    },
  });
}
