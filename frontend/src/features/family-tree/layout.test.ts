import { describe, expect, it } from "vitest";
import type { FamilyGraphResponse, Person } from "@/api/client";
import {
  computeFamilyTreeLayout,
  personNodeId,
  unionNodeId,
} from "./layout";

function makePerson(id: string, firstName: string, isSelf = false): Person {
  return {
    id,
    owner_id: "owner-1",
    first_name: firstName,
    last_name: "Rahman",
    nickname: null,
    gender: null,
    birth_date: null,
    birth_date_precision: "unknown",
    death_date: null,
    death_date_precision: "unknown",
    is_living: true,
    is_self: isSelf,
    avatar_url: null,
    location: null,
    occupation: null,
    bio: null,
    contact_info: {},
    created_at: "2026-01-01T00:00:00Z",
    updated_at: "2026-01-01T00:00:00Z",
  };
}

describe("computeFamilyTreeLayout", () => {
  it("lays out parents above their union junction node and children below", async () => {
    const graph: FamilyGraphResponse = {
      root_person_id: "child-1",
      people: [
        makePerson("parent-a", "Hassan"),
        makePerson("parent-b", "Zainab"),
        makePerson("child-1", "Alice", true),
        makePerson("child-2", "Farid"),
      ],
      unions: [
        {
          id: "union-1",
          owner_id: "owner-1",
          partner_a_id: "parent-a",
          partner_b_id: "parent-b",
          union_type: "marriage",
          start_date: null,
          end_date: null,
          notes: null,
          created_at: "2026-01-01T00:00:00Z",
          updated_at: "2026-01-01T00:00:00Z",
        },
      ],
      union_children: [
        {
          union_id: "union-1",
          child_id: "child-1",
          relationship_kind: "biological",
          birth_order: 1,
          created_at: "2026-01-01T00:00:00Z",
        },
        {
          union_id: "union-1",
          child_id: "child-2",
          relationship_kind: "adopted",
          birth_order: 2,
          created_at: "2026-01-01T00:00:00Z",
        },
      ],
    };

    const result = await computeFamilyTreeLayout(graph, "child-1");

    expect(result.nodes).toHaveLength(5); // 4 people + 1 union
    expect(result.edges).toHaveLength(4); // 2 partner edges + 2 child edges

    const parentNode = result.nodes.find(
      (n) => n.id === personNodeId("parent-a"),
    );
    const unionNode = result.nodes.find((n) => n.id === unionNodeId("union-1"));
    const childNode = result.nodes.find(
      (n) => n.id === personNodeId("child-1"),
    );

    expect(parentNode).toBeDefined();
    expect(unionNode).toBeDefined();
    expect(childNode).toBeDefined();
    expect(parentNode!.position.y).toBeLessThan(unionNode!.position.y);
    expect(unionNode!.position.y).toBeLessThan(childNode!.position.y);

    const adoptedEdge = result.edges.find(
      (e) => e.id === "child:union-1->child-2",
    );
    expect(adoptedEdge?.label).toBe("adopted");
    expect(adoptedEdge?.style?.strokeDasharray).toBeTruthy();
  });

  it("handles an empty graph cleanly", async () => {
    const result = await computeFamilyTreeLayout({
      root_person_id: null,
      people: [],
      unions: [],
      union_children: [],
    });
    expect(result.nodes).toEqual([]);
    expect(result.edges).toEqual([]);
  });
});
