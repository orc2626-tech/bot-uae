import clsx from 'clsx';

type BadgeVariant = 'default' | 'success' | 'warning' | 'danger' | 'info' | 'neutral';

interface BadgeProps {
  children: React.ReactNode;
  variant?: BadgeVariant;
  size?: 'sm' | 'md';
  dot?: boolean;
  pulse?: boolean;
}

const variantStyles: Record<BadgeVariant, string> = {
  default: 'bg-gray-500/20 text-gray-300 border-gray-500/30',
  success: 'bg-profit/20 text-profit border-profit/30',
  warning: 'bg-warning/20 text-warning border-warning/30',
  danger: 'bg-loss/20 text-loss border-loss/30',
  info: 'bg-primary-500/20 text-primary-400 border-primary-500/30',
  neutral: 'bg-gray-600/20 text-gray-400 border-gray-600/30',
};

const dotStyles: Record<BadgeVariant, string> = {
  default: 'bg-gray-400',
  success: 'bg-profit',
  warning: 'bg-warning',
  danger: 'bg-loss',
  info: 'bg-primary-400',
  neutral: 'bg-gray-500',
};

export function Badge({
  children,
  variant = 'default',
  size = 'sm',
  dot = false,
  pulse = false,
}: BadgeProps) {
  return (
    <span
      className={clsx(
        'inline-flex items-center gap-1.5 font-medium border rounded-full',
        variantStyles[variant],
        size === 'sm' && 'px-2 py-0.5 text-xs',
        size === 'md' && 'px-2.5 py-1 text-sm'
      )}
    >
      {dot && (
        <span className="relative flex h-2 w-2">
          {pulse && (
            <span
              className={clsx(
                'animate-ping absolute inline-flex h-full w-full rounded-full opacity-75',
                dotStyles[variant]
              )}
            />
          )}
          <span
            className={clsx('relative inline-flex rounded-full h-2 w-2', dotStyles[variant])}
          />
        </span>
      )}
      {children}
    </span>
  );
}

export function StatusBadge({ status }: { status: string }) {
  const getVariant = (): BadgeVariant => {
    const s = status.toLowerCase();
    if (s === 'working' || s === 'entry_filled' || s === 'active') return 'success';
    if (s === 'closed' || s === 'closed_tp' || s === 'closed_sl') return 'neutral';
    if (s === 'canceled' || s === 'cancelled') return 'warning';
    if (s === 'error' || s === 'failed') return 'danger';
    return 'default';
  };

  return (
    <Badge variant={getVariant()} dot pulse={status.toLowerCase() === 'working'}>
      {status}
    </Badge>
  );
}
