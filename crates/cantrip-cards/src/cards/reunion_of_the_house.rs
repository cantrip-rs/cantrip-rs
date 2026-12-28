use cantrip_api::*;
use cantrip_mechanics::{effects, select, targets};
use cantrip_oracle as oracle;

/// "Any number of target creature cards with total power 10 or less from your graveyard" (CR 601.2c, 208.1): the powers are added up as
/// the targets are chosen and again as the spell resolves, when a total above 10 makes every one of them illegal (CR 608.2b).
const CREATURE_CARDS_WITH_TOTAL_POWER_10_OR_LESS: TargetSpec =
    TargetSpec { min: 0, max: TargetSpec::ANY_NUMBER, ..targets::CREATURE_CARD_IN_YOUR_GRAVEYARD }
        .together(select::total_power_at_most(10))
        .labelled("Creature cards to return to the battlefield");

/// "Return [them] to the battlefield. Exile Reunion of the House." (CR 608.2c): the spell exiles itself as part of resolving, so one that
/// does not resolve goes to the graveyard.
fn return_them_and_exile_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::return_targets_to_battlefield(g, item)?;
    g.end_sentence();
    g.exile(item.object);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[CREATURE_CARDS_WITH_TOTAL_POWER_10_OR_LESS], return_them_and_exile_this),
    ..oracle::REUNION_OF_THE_HOUSE
};
