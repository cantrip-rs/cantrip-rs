use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Add {R}{R}{R}{R}{R}{R}{R}. Spend this mana only to cast artifact or creature spells." (CR 106.4, 106.6): seven red mana,
/// all at once to the spell's controller, each restricted to spells that are artifacts or creatures (a spell with either type
/// may be paid with it, CR 205.2a).
fn add_red_for_artifact_or_creature_spells(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_restricted_mana(item.controller, Mana::R, 7, ManaRestriction::ARTIFACT_OR_CREATURE_SPELLS);
    Ok(())
}

pub static CARD: CardDef = CardDef { spell: spell(&[], add_red_for_artifact_or_creature_spells), ..oracle::GEOSURGE };
