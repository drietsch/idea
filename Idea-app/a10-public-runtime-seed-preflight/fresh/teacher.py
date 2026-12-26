"""Fresh synthetic set-membership teacher. No language strings, candidate AST, or corpus."""
IDS = tuple(f"seed-sim-{i:02}" for i in range(1, 7))
PROFILES = {IDS[0]: "two_pass_and_failure", IDS[1]: "both_overlap_and_external_scope"}
SPEC = {"schema": "idea-a9j-procedural-spec-v1", "closed_grammar_domain_attested": True,
        "operational_domain": "finite_complete_set_world_1_to_4_v1",
        "grammar_version": "a9j-complete-two-literal-set-grammar-v1"}

def selected_label(inquiry_id, world):
    # Only external synthetic teacher labels. Two internal simulator profiles use their own code.
    u, r, s = map(set, (world["universe"], world["restrictor"], world["scope"]))
    if world["complete_membership"] is not True or not 1 <= len(u) <= 4 or not r <= u or not s <= u:
        raise ValueError("outside complete finite synthetic domain")
    n, m = len(r & s), len(r - s)
    if inquiry_id == IDS[2]:
        return n == 1
    if inquiry_id == IDS[3]:
        return n >= 2
    if inquiry_id == IDS[4]:
        return n > m
    if inquiry_id == IDS[5]:
        return m == 0
    raise ValueError("unrecognized independently authored external teacher")
