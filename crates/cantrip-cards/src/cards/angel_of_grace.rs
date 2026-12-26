use cantrip_api::*;
use cantrip_mechanics::{replacements, triggers::THIS_ENTERS};
use cantrip_oracle as oracle;

/// "Your life total becomes 10" (CR 119.5): a gain or a loss of the difference.
fn your_life_total_becomes_10(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.set_life_total(item.controller, 10);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            THIS_ENTERS,
            replacements::make_replacement_this_turn,
            "When this creature enters, until end of turn, damage that would reduce your life total to less than 1 reduces it to 1 instead.",
        ),
        ability(cost("{4}{W}{W}").and(EXILE_THIS), your_life_total_becomes_10, "{4}{W}{W}, Exile this card from your graveyard: Your life total becomes 10.")
            .from(ZoneKind::Graveyard),
    ],
    granted_replacements: &[granted_replacement(
        ReplacementKind::LifeChange,
        |q, asker, _, proposal| replacements::damage_would_reduce_your_life_below::<1>(q, asker, proposal),
        |q, asker, _, proposal| replacements::reduces_your_life_to::<1>(q, asker, proposal),
        "damage reduces your life total to 1 instead",
    )
    .text("until end of turn, damage that would reduce your life total to less than 1 reduces it to 1 instead.")],
    ..oracle::ANGEL_OF_GRACE
};
