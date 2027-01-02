use cantrip_api::*;
use cantrip_mechanics::tokens;
use cantrip_oracle as oracle;

/// "Create a 0/3 blue Crab creature token. Investigate." (CR 111.1, 701.16a): one Crab and one Clue, both under the spell's controller.
fn crab_and_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::CRAB_0_3, 1)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], crab_and_investigate),
    ..oracle::HARD_EVIDENCE
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE, &tokens::CRAB_0_3];
