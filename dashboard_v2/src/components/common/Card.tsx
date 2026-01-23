import { ReactNode } from 'react';
import clsx from 'clsx';

interface CardProps {
  children: ReactNode;
  className?: string;
  title?: string;
  subtitle?: string;
  action?: ReactNode;
}

export function Card({ children, className, title, subtitle, action }: CardProps) {
  return (
    <div
      className={clsx(
        'bg-surface-card rounded-lg border border-gray-700/50 shadow-lg',
        className
      )}
    >
      {(title || action) && (
        <div className="flex items-center justify-between px-4 py-3 border-b border-gray-700/50">
          <div>
            {title && <h3 className="text-sm font-medium text-gray-100">{title}</h3>}
            {subtitle && <p className="text-xs text-gray-400 mt-0.5">{subtitle}</p>}
          </div>
          {action && <div>{action}</div>}
        </div>
      )}
      <div className="p-4">{children}</div>
    </div>
  );
}

interface StatCardProps {
  title: string;
  value: string | number;
  subtitle?: string;
  trend?: 'up' | 'down' | 'neutral';
  trendValue?: string;
  icon?: ReactNode;
  className?: string;
}

export function StatCard({
  title,
  value,
  subtitle,
  trend,
  trendValue,
  icon,
  className,
}: StatCardProps) {
  return (
    <div
      className={clsx(
        'bg-surface-card rounded-lg border border-gray-700/50 p-4 shadow-lg',
        className
      )}
    >
      <div className="flex items-start justify-between">
        <div className="flex-1">
          <p className="text-xs font-medium text-gray-400 uppercase tracking-wider">
            {title}
          </p>
          <p className="mt-2 text-2xl font-semibold text-gray-100">{value}</p>
          {(subtitle || trendValue) && (
            <div className="mt-1 flex items-center gap-2">
              {trendValue && (
                <span
                  className={clsx(
                    'text-xs font-medium',
                    trend === 'up' && 'text-profit',
                    trend === 'down' && 'text-loss',
                    trend === 'neutral' && 'text-gray-400'
                  )}
                >
                  {trend === 'up' && '+'}
                  {trendValue}
                </span>
              )}
              {subtitle && <span className="text-xs text-gray-500">{subtitle}</span>}
            </div>
          )}
        </div>
        {icon && (
          <div className="p-2 bg-primary-500/10 rounded-lg text-primary-400">
            {icon}
          </div>
        )}
      </div>
    </div>
  );
}
