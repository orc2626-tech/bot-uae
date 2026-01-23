import { AlertTriangle, CheckCircle, XCircle, Clock } from 'lucide-react';
import clsx from 'clsx';

interface CircuitBreakerCardProps {
  name: string;
  description: string;
  status: 'ok' | 'warning' | 'triggered';
  currentValue?: string | number;
  limitValue?: string | number;
  lastTriggered?: string;
}

export function CircuitBreakerCard({
  name,
  description,
  status,
  currentValue,
  limitValue,
  lastTriggered,
}: CircuitBreakerCardProps) {
  const getStatusIcon = () => {
    switch (status) {
      case 'ok':
        return <CheckCircle className="w-5 h-5 text-profit" />;
      case 'warning':
        return <AlertTriangle className="w-5 h-5 text-warning" />;
      case 'triggered':
        return <XCircle className="w-5 h-5 text-loss" />;
    }
  };

  const getStatusColor = () => {
    switch (status) {
      case 'ok':
        return 'border-profit/30 bg-profit/5';
      case 'warning':
        return 'border-warning/30 bg-warning/5';
      case 'triggered':
        return 'border-loss/30 bg-loss/5';
    }
  };

  const getStatusText = () => {
    switch (status) {
      case 'ok':
        return 'OK';
      case 'warning':
        return 'WARNING';
      case 'triggered':
        return 'TRIGGERED';
    }
  };

  return (
    <div className={clsx(
      'rounded-lg border p-4 transition-all',
      getStatusColor()
    )}>
      <div className="flex items-start justify-between">
        <div className="flex items-center gap-3">
          {getStatusIcon()}
          <div>
            <h3 className="font-medium text-gray-100">{name}</h3>
            <p className="text-xs text-gray-400 mt-0.5">{description}</p>
          </div>
        </div>
        <span className={clsx(
          'text-xs font-semibold px-2 py-1 rounded',
          status === 'ok' && 'bg-profit/20 text-profit',
          status === 'warning' && 'bg-warning/20 text-warning',
          status === 'triggered' && 'bg-loss/20 text-loss'
        )}>
          {getStatusText()}
        </span>
      </div>

      {(currentValue !== undefined || limitValue !== undefined) && (
        <div className="mt-3 flex items-center justify-between text-sm">
          <span className="text-gray-400">Current</span>
          <div className="flex items-center gap-2">
            <span className={clsx(
              'font-medium',
              status === 'ok' ? 'text-gray-200' : status === 'warning' ? 'text-warning' : 'text-loss'
            )}>
              {currentValue}
            </span>
            {limitValue !== undefined && (
              <>
                <span className="text-gray-600">/</span>
                <span className="text-gray-400">{limitValue}</span>
              </>
            )}
          </div>
        </div>
      )}

      {lastTriggered && (
        <div className="mt-2 flex items-center gap-1 text-xs text-gray-500">
          <Clock className="w-3 h-3" />
          <span>Last triggered: {lastTriggered}</span>
        </div>
      )}
    </div>
  );
}
