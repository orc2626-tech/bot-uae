import { useAppState } from '../hooks/useAppState';
import { LoadingPage } from '../components/common/Loading';
import { Card } from '../components/common/Card';
import { Badge, StatusBadge } from '../components/common/Badge';
import { formatQuantity, formatDateTime, formatTimeAgo, formatUSD } from '../utils/formatters';
import { History, Download, Filter, AlertCircle } from 'lucide-react';

export function TradeHistory() {
  const { data, isLoading, isError } = useAppState();

  if (isLoading) {
    return <LoadingPage />;
  }

  if (isError || !data) {
    return (
      <div className="flex items-center justify-center min-h-96">
        <div className="text-center">
          <p className="text-loss text-lg">Failed to connect to backend</p>
          <p className="text-gray-500 text-sm mt-2">Make sure the Rust backend is running on port 8080</p>
        </div>
      </div>
    );
  }

  const positions = data.positions;
  const decisionLog = data.diagnostics?.decision_log ?? [];

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-2xl font-bold text-gray-100">Trade History</h1>
          <p className="text-gray-400 text-sm mt-1">
            Historical trades and decision log
          </p>
        </div>
        <div className="flex gap-2">
          <button className="flex items-center gap-2 px-3 py-2 bg-surface-card border border-gray-700 rounded-lg text-sm text-gray-300 hover:bg-surface-hover transition-colors">
            <Filter className="w-4 h-4" />
            Filter
          </button>
          <button className="flex items-center gap-2 px-3 py-2 bg-surface-card border border-gray-700 rounded-lg text-sm text-gray-300 hover:bg-surface-hover transition-colors">
            <Download className="w-4 h-4" />
            Export CSV
          </button>
        </div>
      </div>

      <Card title="Current Positions" subtitle={`${positions.length} active`}>
        {positions.length === 0 ? (
          <div className="flex flex-col items-center justify-center py-12 text-gray-500">
            <History className="w-12 h-12 mb-3 opacity-50" />
            <p className="text-sm">No active positions</p>
            <p className="text-xs text-gray-600 mt-1">Positions will appear here when opened</p>
          </div>
        ) : (
          <div className="overflow-x-auto">
            <table className="w-full text-sm">
              <thead>
                <tr className="text-xs text-gray-500 uppercase tracking-wider border-b border-gray-700/50">
                  <th className="text-left py-3 px-3">Symbol</th>
                  <th className="text-right py-3 px-3">Qty</th>
                  <th className="text-right py-3 px-3">Entry Price</th>
                  <th className="text-right py-3 px-3">TP / SL</th>
                  <th className="text-center py-3 px-3">Status</th>
                  <th className="text-right py-3 px-3">Opened</th>
                  <th className="text-left py-3 px-3">Notes</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-gray-700/30">
                {positions.map((pos) => (
                  <tr key={pos.list_client_order_id || pos.symbol} className="hover:bg-surface-hover/50">
                    <td className="py-3 px-3">
                      <div className="flex items-center gap-2">
                        <span className="font-medium text-gray-100">{pos.symbol}</span>
                        {pos.adopted && <Badge variant="warning" size="sm">Adopted</Badge>}
                      </div>
                    </td>
                    <td className="py-3 px-3 text-right text-gray-300">
                      {formatQuantity(pos.qty, pos.symbol)}
                    </td>
                    <td className="py-3 px-3 text-right text-gray-300">
                      {formatUSD(pos.entry_price)}
                    </td>
                    <td className="py-3 px-3 text-right">
                      <span className="text-profit">{formatUSD(pos.tp_price)}</span>
                      <span className="text-gray-600 mx-1">/</span>
                      <span className="text-loss">{formatUSD(pos.sl_stop)}</span>
                    </td>
                    <td className="py-3 px-3 text-center">
                      <StatusBadge status={pos.stage} />
                    </td>
                    <td className="py-3 px-3 text-right text-gray-400 text-xs">
                      {formatTimeAgo(pos.opened_at_ms)}
                    </td>
                    <td className="py-3 px-3 text-gray-500 text-xs max-w-xs truncate">
                      {pos.note || (pos.oco_active ? 'OCO Active' : '-')}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      <Card title="Decision Log" subtitle={`Last ${decisionLog.length} decisions`}>
        {decisionLog.length === 0 ? (
          <div className="flex flex-col items-center justify-center py-12 text-gray-500">
            <AlertCircle className="w-12 h-12 mb-3 opacity-50" />
            <p className="text-sm">No decision history</p>
            <p className="text-xs text-gray-600 mt-1">Decisions will be logged as the bot runs</p>
          </div>
        ) : (
          <div className="overflow-x-auto max-h-96 scrollbar-thin">
            <table className="w-full text-sm">
              <thead className="sticky top-0 bg-surface-card">
                <tr className="text-xs text-gray-500 uppercase tracking-wider border-b border-gray-700/50">
                  <th className="text-left py-3 px-3">Time</th>
                  <th className="text-left py-3 px-3">Symbol</th>
                  <th className="text-center py-3 px-3">Decision</th>
                  <th className="text-left py-3 px-3">Reason</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-gray-700/30">
                {[...decisionLog].reverse().map((entry, idx) => (
                  <tr key={`${entry.ts_ms}-${idx}`} className="hover:bg-surface-hover/50">
                    <td className="py-2 px-3 text-gray-400 text-xs whitespace-nowrap">
                      {formatDateTime(entry.ts_ms)}
                    </td>
                    <td className="py-2 px-3">
                      <Badge variant="info" size="sm">{entry.symbol}</Badge>
                    </td>
                    <td className="py-2 px-3 text-center">
                      <Badge
                        variant={
                          entry.decision === 'TRY_BUY' ? 'success' :
                          entry.decision === 'BLOCKED' ? 'danger' :
                          'neutral'
                        }
                        size="sm"
                      >
                        {entry.decision}
                      </Badge>
                    </td>
                    <td className="py-2 px-3 text-gray-400 text-xs max-w-md truncate">
                      {entry.reason || '-'}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
      </Card>

      <div className="bg-surface-card rounded-lg border border-gray-700/50 p-6">
        <div className="flex items-start gap-4">
          <div className="p-3 bg-primary-500/10 rounded-lg">
            <History className="w-6 h-6 text-primary-400" />
          </div>
          <div>
            <h3 className="text-lg font-medium text-gray-100">Trade History Storage</h3>
            <p className="text-sm text-gray-400 mt-1">
              Full trade history with P&L tracking will be available in a future update. 
              Currently showing active positions and recent decision log from the backend state.
            </p>
            <p className="text-xs text-gray-500 mt-2">
              The backend stores decisions in memory. For persistent history, consider integrating 
              with a database or file-based storage.
            </p>
          </div>
        </div>
      </div>
    </div>
  );
}
