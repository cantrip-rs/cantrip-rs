use cantrip_api::*;
use cantrip_mechanics::{library, triggers};
use cantrip_oracle as oracle;

/// "Whenever a Goblin or Orc you control deals combat damage to a player" (CR 510.2, 603.2): one trigger for each such
/// creature and player, the words read through this card's text (CR 612.2).
fn a_goblin_or_orc_you_control_deals_combat_damage(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let Event::Damage { source, .. } = event else { return None };
    let words = q.words(me.source);
    let chars = q.chars(*source);
    if !chars.has_subtype(words.subtype(Subtype::Goblin)) && !chars.has_subtype(words.subtype(Subtype::Orc)) {
        return None;
    }
    triggers::creature_you_control_deals_combat_damage_to_player(q, me, event)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::DAMAGE, a_goblin_or_orc_you_control_deals_combat_damage),
        library::exile_top_card_play_this_turn,
        "Whenever a Goblin or Orc you control deals combat damage to a player, exile the top card of your library. You may play that card this turn.",
    )],
    ..oracle::MORIA_MARAUDER
};
