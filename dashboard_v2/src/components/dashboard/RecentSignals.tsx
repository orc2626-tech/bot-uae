import { useAppState } from '../../hooks/useAppState';
import { Card } from '../common/Card';
import { Badge } from '../common/Badge';
import { formatTimestamp } from '../../utils/formatters';
import { ArrowRight, Ban, CheckCircle, AlertCircle } from 'lucide-react';
import clsx from 'clsx';

export function RecentSignals() {
  const { data } = useAppState();
  const decisionLog = data?.diagnostics?.decision_log ?? [];
  const recentSignals = decisionLog.slice(-10).reverse();

  if (recentSignals.length === 0) {
    return (
      <Card title="Recent Signals" subtitle="Last 10 decisions">
        <div className="flex flex-col items-center justify-center py-8 text-gray-500">
          <AlertCircle className="w-8 h-8 mb-2 opacity-50" />
          <p className="text-sm">No recent signals</p>
        </div>
      </Card>
    );
  }

  return (
    <Card title="Recent Signals" subtitle="Last 10 decisions">
      <div className="space-y-2 max-h-80 overflow-y-auto scrollbar-thin">
        {recentSignals.map((entry, idx) => (
          <SignalEntry key={`${entry.ts_ms}-${idx}`} entry={entry} />
        ))}
      </div>
    </Card>
  );
}

interface SignalEntryProps {
  entry: {
    ts_ms: number;
    symbol: string;
    decision: string;
    reason: string;
  };
}

function SignalEntry({ entry }: SignalEntryProps) {
  const getDecisionIcon = () => {
    const d = entry.decision.toUpperCase();
    if (d === 'TRY_BUY' || d === 'BUY') {
      return <CheckCircle className="w-4 h-4 text-profit" />;
    }
    if (d === 'BLOCKED' || d === 'NO_TRADE') {
      return <Ban className="w-4 h-4 text-gray-500" />;
    }
    return <ArrowRight className="w-4 h-4 text-gray-400" />;
  };

  const getDecisionVariant = (): 'success' | 'danger' | 'warning' | 'neutral' => {
    const d = entry.decision.toUpperCase();
    if (d === 'TRY_BUY' || d === 'BUY') return 'success';
    if (d === 'BLOCKED') return 'danger';
    if (d === 'NO_TRADE') return 'neutral';
    return 'warning';
  };

  return (
    <div className="flex items-start gap-3 p-2 rounded-lg hover:bg-surface-hover/50 transition-colors">
      <div className="mt-0.5">{getDecisionIcon()}</div>
      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-2 flex-wrap">
          <Badge variant="info" size="sm">{entry.symbol}</Badge>
          <Badge variant={getDecisionVariant()} size="sm">{entry.decision}</Badge>
          <span className="text-xs text-gray-500">{formatTimestamp(entry.ts_ms)}</span>
        </div>
        {entry.reason && (
          <p className={clsx(
            'mt-1 text-xs truncate',
            entry.decision.toUpperCase() === 'BLOCKED' ? 'text-gray-500' : 'text-gray-400'
          )}>
            {entry.reason}
          </p>
        )}
      </div>
    </div>
  );
}
