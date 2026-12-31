use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target creature gains islandwalk until end of turn." (CR 702.14a, 611.2a, 612): `gain_until_end_of_turn` reads the land
/// type through the words of this spell's text.
fn gains_islandwalk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    effects::gain_until_end_of_turn(g, item.object, creature, Keyword::Islandwalk);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(gains_islandwalk, "Target creature gains islandwalk until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::target_creature_gets::<2, -1>, "Target creature gets +2/-1 until end of turn.").targets(&[targets::CREATURE]),
    mode(effects::target_player_discards::<1>, "Target player discards a card.").targets(&[targets::PLAYER]),
]);

pub static CARD: CardDef = CardDef { spell: Some(SpellDef::MODAL), modal: Some(&MODAL), ..oracle::PIRACY_CHARM };
