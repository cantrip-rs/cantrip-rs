use cantrip_api::*;
use cantrip_mechanics::{effects, history, replacements};
use cantrip_oracle as oracle;

/// "All creatures get -2/-2 until end of turn. Exile all creature cards in all graveyards that were put there from the battlefield
/// this turn. If a creature would die this turn, exile it instead." (CR 611.2c, 608.2c, 614.1a): the creatures the -2/-2 kills are
/// still on the battlefield as the cards are exiled, and are exiled by the replacement once the spell has resolved.
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::pump_all_creatures(g, item.object, -2, -2);
    g.end_sentence();
    let players: Vec<PlayerId> = g.state().apnap().collect();
    let mut cards: Vec<ObjectId> = Vec::new();
    for player in players {
        cards.extend(history::put_into_graveyard_from_battlefield_this_turn(g, player).into_iter().filter(|&id| g.chars(id).is(CardType::Creature)));
    }
    g.exile_all(&cards);
    g.end_sentence();
    replacements::make_replacement_this_turn(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], effect),
    granted_replacements: &[granted_replacement(
        ReplacementKind::ZoneChange,
        replacements::creature_would_die_this_turn,
        replacements::exile_instead_apply_granted,
        "exiled instead of dying",
    )
    .text("If a creature would die this turn, exile it instead.")],
    ..oracle::CRY_OF_THE_CARNARIUM
};
