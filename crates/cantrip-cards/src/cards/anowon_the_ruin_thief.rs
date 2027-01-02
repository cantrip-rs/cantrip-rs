use cantrip_api::*;
use cantrip_mechanics::{lands, statics, triggers};
use cantrip_oracle as oracle;

/// "That player mills a card for each 1 damage dealt to them. If the player mills at least one creature card this way, you draw a
/// card." (CR 701.17a, 701.17c): the combat damage your Rogues dealt that player, milled together; one card drawn however many of
/// those milled are creature cards, wherever they went.
fn that_player_mills_and_you_may_draw(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = item.subject.player() else { return Ok(()) };
    let milled = g.mill(player, item.matched_damage_amount());
    g.end_sentence();
    if milled.iter().any(|&card| g.chars(card).is(CardType::Creature)) {
        g.draw(item.controller, 1);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        statics::other_of_subtype_you_control::<{ lands::sub(Subtype::Rogue) }>,
        statics::plus_pt::<1, 1>,
        "Other Rogues you control get +1/+1.",
    )],
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, triggers::subtype_you_control_deal_combat_damage_to_player::<{ lands::sub(Subtype::Rogue) }>),
        that_player_mills_and_you_may_draw,
        "Whenever one or more Rogues you control deal combat damage to a player, that player mills a card for each 1 damage dealt to them. If the player mills at least one creature card this way, you draw a card.",
    )
    .sums_per_subject()
    .damage_amount()],
    ..oracle::ANOWON_THE_RUIN_THIEF
};
