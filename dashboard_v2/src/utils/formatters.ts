import { format, formatDistanceToNow } from 'date-fns';

export function formatPrice(price: number, decimals = 2): string {
  if (price >= 1000) {
    return price.toLocaleString('en-US', {
      minimumFractionDigits: decimals,
      maximumFractionDigits: decimals,
    });
  }
  return price.toFixed(decimals);
}

export function formatUSD(value: number, decimals = 2): string {
  return `$${formatPrice(value, decimals)}`;
}

export function formatPercent(value: number, decimals = 2): string {
  return `${(value * 100).toFixed(decimals)}%`;
}

export function formatPercentRaw(value: number, decimals = 2): string {
  return `${value.toFixed(decimals)}%`;
}

export function formatTimestamp(ms: number): string {
  if (!ms || ms <= 0) return '-';
  return format(new Date(ms), 'HH:mm:ss');
}

export function formatDateTime(ms: number): string {
  if (!ms || ms <= 0) return '-';
  return format(new Date(ms), 'yyyy-MM-dd HH:mm:ss');
}

export function formatTimeAgo(ms: number): string {
  if (!ms || ms <= 0) return '-';
  return formatDistanceToNow(new Date(ms), { addSuffix: true });
}

export function formatDuration(ms: number): string {
  if (ms < 0) return '-';
  const seconds = Math.floor(ms / 1000);
  const minutes = Math.floor(seconds / 60);
  const hours = Math.floor(minutes / 60);
  
  if (hours > 0) {
    return `${hours}h ${minutes % 60}m`;
  }
  if (minutes > 0) {
    return `${minutes}m ${seconds % 60}s`;
  }
  return `${seconds}s`;
}

export function formatQuantity(qty: number, symbol: string): string {
  if (symbol.includes('BTC')) {
    return qty.toFixed(6);
  }
  if (symbol.includes('ETH')) {
    return qty.toFixed(5);
  }
  return qty.toFixed(4);
}

export function formatCompact(value: number): string {
  if (value >= 1_000_000) {
    return `${(value / 1_000_000).toFixed(1)}M`;
  }
  if (value >= 1_000) {
    return `${(value / 1_000).toFixed(1)}K`;
  }
  return value.toFixed(0);
}

export function classNames(...classes: (string | boolean | undefined | null)[]): string {
  return classes.filter(Boolean).join(' ');
}
