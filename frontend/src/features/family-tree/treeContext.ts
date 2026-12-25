import { createContext, useContext } from "react";
import type { Person, QuickFamilyRelation } from "@/api/client";

export interface FamilyTreeActions {
  onSelectPerson: (personId: string) => void;
  onQuickAdd: (person: Person, relation: QuickFamilyRelation) => void;
}

export const FamilyTreeActionsContext = createContext<FamilyTreeActions>({
  onSelectPerson: () => {},
  onQuickAdd: () => {},
});

export function useFamilyTreeActions(): FamilyTreeActions {
  return useContext(FamilyTreeActionsContext);
}
