import { useState } from 'react';
import { useAppState } from '../../hooks/useAppState';
import { useUpdateHolding } from '../../hooks/useControls';
import { Card } from '../common/Card';
import { Button } from '../common/Button';
import { Badge } from '../common/Badge';
import { Eye, ShieldAlert, Save } from 'lucide-react';
import clsx from 'clsx';

export function HoldingSettings() {
  const { data } = useAppState();
  const runtime = data?.runtime;
  const updateHoldingMutation = useUpdateHolding();

  const [enabled, setEnabled] = useState(runtime?.holding_awareness_enabled ?? true);
  const [minUsdt, setMinUsdt] = useState(runtime?.holding_min_usdt_value ?? 20);
  const [policy, setPolicy] = useState(runtime?.holding_policy ?? 'warn');

  const hasChanges =
    enabled !== runtime?.holding_awareness_enabled ||
    minUsdt !== runtime?.holding_min_usdt_value ||
    policy !== runtime?.holding_policy;

  const handleSave = () => {
    updateHoldingMutation.mutate({
      enabled,
      min_usdt: minUsdt,
      policy,
    });
  };

  return (
    <Card title="Holding Awareness" subtitle="Manual position detection">
      <div className="space-y-4">
        <div className="flex items-center justify-between">
          <div className="flex items-center gap-2">
            <Eye className="w-4 h-4 text-gray-400" />
            <span className="text-sm text-gray-300">Enable Detection</span>
          </div>
          <button
            onClick={() => setEnabled(!enabled)}
            className={clsx(
              'relative inline-flex h-6 w-11 items-center rounded-full transition-colors',
              enabled ? 'bg-primary-600' : 'bg-gray-600'
            )}
          >
            <span
              className={clsx(
                'inline-block h-4 w-4 transform rounded-full bg-white transition-transform',
                enabled ? 'translate-x-6' : 'translate-x-1'
              )}
            />
          </button>
        </div>

        <div>
          <label className="block text-sm text-gray-400 mb-2">
            Minimum Value (USDT)
          </label>
          <input
            type="number"
            value={minUsdt}
            onChange={(e) => setMinUsdt(Number(e.target.value))}
            min={0}
            max={10000}
            step={5}
            className="w-full bg-gray-800 border border-gray-700 rounded-lg px-3 py-2 text-gray-100 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:border-transparent"
          />
          <p className="text-xs text-gray-500 mt-1">
            Holdings below this value will be ignored
          </p>
        </div>

        <div>
          <label className="block text-sm text-gray-400 mb-2">
            Policy
          </label>
          <div className="grid grid-cols-2 gap-2">
            <button
              onClick={() => setPolicy('warn')}
              className={clsx(
                'flex items-center justify-center gap-2 px-4 py-3 rounded-lg border transition-colors',
                policy === 'warn'
                  ? 'bg-primary-500/20 border-primary-500/50 text-primary-400'
                  : 'bg-gray-800 border-gray-700 text-gray-400 hover:bg-gray-700'
              )}
            >
              <Eye className="w-4 h-4" />
              <span className="text-sm font-medium">Warn Only</span>
            </button>
            <button
              onClick={() => setPolicy('block')}
              className={clsx(
                'flex items-center justify-center gap-2 px-4 py-3 rounded-lg border transition-colors',
                policy === 'block'
                  ? 'bg-warning/20 border-warning/50 text-warning'
                  : 'bg-gray-800 border-gray-700 text-gray-400 hover:bg-gray-700'
              )}
            >
              <ShieldAlert className="w-4 h-4" />
              <span className="text-sm font-medium">Block New Buys</span>
            </button>
          </div>
          <p className="text-xs text-gray-500 mt-2">
            {policy === 'warn'
              ? 'Manual holdings will be tracked but won\'t block new entries'
              : 'Manual holdings count toward exposure limit and may block new entries'}
          </p>
        </div>

        <div className="border-t border-gray-700/50 pt-4">
          <Button
            variant="primary"
            onClick={handleSave}
            loading={updateHoldingMutation.isPending}
            disabled={!hasChanges}
            icon={<Save className="w-4 h-4" />}
            className="w-full"
          >
            Save Changes
          </Button>
        </div>

        <div className="bg-gray-800/50 rounded-lg p-3">
          <h4 className="text-xs font-medium text-gray-400 uppercase tracking-wider mb-2">
            Current Settings
          </h4>
          <div className="space-y-1 text-sm">
            <div className="flex justify-between">
              <span className="text-gray-500">Enabled</span>
              <Badge variant={runtime?.holding_awareness_enabled ? 'success' : 'neutral'} size="sm">
                {runtime?.holding_awareness_enabled ? 'YES' : 'NO'}
              </Badge>
            </div>
            <div className="flex justify-between">
              <span className="text-gray-500">Min Value</span>
              <span className="text-gray-300">${runtime?.holding_min_usdt_value ?? 20}</span>
            </div>
            <div className="flex justify-between">
              <span className="text-gray-500">Policy</span>
              <Badge variant={runtime?.holding_policy === 'block' ? 'warning' : 'info'} size="sm">
                {runtime?.holding_policy?.toUpperCase() ?? 'WARN'}
              </Badge>
            </div>
          </div>
        </div>
      </div>
    </Card>
  );
}
