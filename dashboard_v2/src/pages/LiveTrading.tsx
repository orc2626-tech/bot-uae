import { useState } from 'react';
import { useAppState } from '../hooks/useAppState';
import { LoadingPage } from '../components/common/Loading';
import { SymbolSelector, OrderFlowPanel, SignalConditions, MarketOverview } from '../components/live';

export function LiveTrading() {
  const { data, isLoading, isError } = useAppState();
  const [selectedSymbol, setSelectedSymbol] = useState('BTCUSDT');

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

  const symbols = Object.keys(data.markets);
  if (symbols.length > 0 && !symbols.includes(selectedSymbol)) {
    setSelectedSymbol(symbols[0]);
  }

  return (
    <div className="space-y-6">
      <div>
        <h1 className="text-2xl font-bold text-gray-100">Live Trading</h1>
        <p className="text-gray-400 text-sm mt-1">
          Real-time market data and order flow analysis
        </p>
      </div>

      <SymbolSelector
        selectedSymbol={selectedSymbol}
        onSelectSymbol={setSelectedSymbol}
      />

      <div className="grid grid-cols-1 lg:grid-cols-3 gap-6">
        <div className="lg:col-span-2 space-y-6">
          <MarketOverview symbol={selectedSymbol} />
          <OrderFlowPanel symbol={selectedSymbol} />
        </div>
        <div>
          <SignalConditions symbol={selectedSymbol} />
        </div>
      </div>
    </div>
  );
}
