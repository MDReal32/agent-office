import { PanelHeader } from "../dock/PanelHeader";

interface RosterHeaderProps {
  canEdit: boolean;
}

export const RosterHeader = ({ canEdit }: RosterHeaderProps) => (
  <PanelHeader
    title="Rooms and agents"
    note={
      canEdit
        ? "Saved to the workspace, shown on the floor plan at once."
        : "Anyone can hire a new agent. Only the superadmin changes or removes agents and rooms."
    }
  />
);
