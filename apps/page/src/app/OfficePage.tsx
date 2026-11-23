import { useState } from "react";

import { postOfficeMessage } from "../connection/post-office-message";
import { useOfficeConnection } from "../connection/use-office-connection";
import { ChatPanel } from "../panels/ChatPanel";
import { DeskPanel } from "../panels/DeskPanel";
import { StatusBar } from "../panels/StatusBar";
import { OfficeCanvas } from "../scene/OfficeCanvas";
import type { AdminSessionKeeper } from "../session/admin-session-keeper";

interface OfficePageProps {
  keeper: AdminSessionKeeper;
}

export const OfficePage = ({ keeper }: OfficePageProps) => {
  const { office, status } = useOfficeConnection(keeper);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const selectedDesk = selectedId ? office?.desks[selectedId] : undefined;

  return (
    <div className="flex h-full flex-col md:flex-row">
      <main className="relative min-h-[50vh] flex-1">
        {office ? (
          <OfficeCanvas office={office} selectedId={selectedId} onSelect={setSelectedId} />
        ) : (
          <p className="flex h-full items-center justify-center text-slate-400">Opening the office…</p>
        )}
      </main>
      <aside className="flex min-h-0 w-full flex-col border-slate-800 bg-slate-900 md:w-96 md:border-l">
        <StatusBar status={status} office={office} onLeave={() => keeper.end(null)} />
        {selectedDesk && <DeskPanel desk={selectedDesk} onClose={() => setSelectedId(null)} />}
        {office && <ChatPanel office={office} onSend={text => postOfficeMessage(keeper, text)} />}
      </aside>
    </div>
  );
};
