import { describe, expect, it } from "vitest";
import {
  formatPathEdgeLabel,
  formatSocialRelationLabel,
} from "./relationship";

describe("formatSocialRelationLabel", () => {
  it("renders contextual boyfriend, girlfriend, and partner labels for dating ties", () => {
    expect(
      formatSocialRelationLabel("dating", { targetGender: "female" }),
    ).toBe("Girlfriend");
    expect(formatSocialRelationLabel("dating", { targetGender: "male" })).toBe(
      "Boyfriend",
    );
    expect(formatSocialRelationLabel("dating", { targetGender: null })).toBe(
      "Partner",
    );

    expect(
      formatSocialRelationLabel("ex_partner", { targetGender: "female" }),
    ).toBe("Ex-Girlfriend");
    expect(
      formatSocialRelationLabel("ex_partner", { targetGender: "male" }),
    ).toBe("Ex-Boyfriend");
    expect(
      formatSocialRelationLabel("ex_partner", { targetGender: "non_binary" }),
    ).toBe("Ex-Partner");
  });

  it("formats directional mentor/introduced_by and custom labels", () => {
    expect(
      formatSocialRelationLabel("mentor", { direction: "outgoing" }),
    ).toBe("Mentee");
    expect(
      formatSocialRelationLabel("mentor", { direction: "incoming" }),
    ).toBe("Mentor");
    expect(
      formatSocialRelationLabel("custom", { customLabel: "Gym buddy" }),
    ).toBe("Gym buddy");
  });

  it("formats path edge labels cleanly", () => {
    expect(
      formatPathEdgeLabel(
        {
          category: "romantic",
          relation_type: "dating",
          label: "dating",
          how_we_met: null,
        },
        "female",
      ),
    ).toBe("Girlfriend");
    expect(
      formatPathEdgeLabel({
        category: "family",
        relation_type: "parent_of",
        label: "parent of",
        how_we_met: null,
      }),
    ).toBe("parent of");
  });
});
