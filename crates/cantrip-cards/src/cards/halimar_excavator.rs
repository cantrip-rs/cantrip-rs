use cantrip_api::*;
use cantrip_mechanics::{lands, permanents_with_subtype_you_control, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever this creature or another Ally you control enters, target player mills X cards, where X is the number of Allies you
/// control." (CR 603.6a, 608.2h, 701.17a): the Allies are counted as the ability resolves, this creature among them while
/// it is one, "Ally" read through the words of its text (CR 612.2).
fn target_player_mills_a_card_per_ally_you_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let ally = g.words(item.object).subtype(Subtype::Ally);
    let allies = permanents_with_subtype_you_control(g, item.controller, ally);
    g.mill(player, allies as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, triggers::this_or_another_of_subtype_you_control_enters::<{ lands::sub(Subtype::Ally) }>),
        target_player_mills_a_card_per_ally_you_control,
        "Whenever this creature or another Ally you control enters, target player mills X cards, where X is the number of Allies you control.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::HALIMAR_EXCAVATOR
};
