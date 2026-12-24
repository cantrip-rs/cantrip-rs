use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "This creature gains shroud until end of turn and can't be blocked this turn" (CR 702.18a, 509.1b): one instruction of two
/// continuous effects from the ability's source, both of which do nothing once it has left the battlefield (CR 400.7).
fn gains_shroud_and_cant_be_blocked_this_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.one_instruction(&mut |g| {
        effects::this_gains_shroud(g, item)?;
        effects::this_cant_be_blocked_this_turn(g, item)
    })
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        discard_cards(1),
        gains_shroud_and_cant_be_blocked_this_turn,
        "Discard a card: This creature gains shroud until end of turn and can't be blocked this turn.",
    )],
    ..oracle::CEPHALID_INKSHROUDER
};
