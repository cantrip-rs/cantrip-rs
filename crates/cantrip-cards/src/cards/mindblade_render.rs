use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Whenever your opponents are dealt combat damage, if any of that damage was dealt by a Warrior" (CR 510.2, 603.2c, 603.4): any
/// player's Warrior, dealing it to any opponent of this creature's controller; once for one time combat damage is dealt.
fn an_opponent_combat_damage_by_a_warrior(q: &dyn Query, me: &Asker, dealt: &DamageDealt) -> bool {
    dealt.combat
        && matches!(dealt.target, Target::Player(p) if q.state().opponents(me.controller).any(|o| o == p))
        && dealt.chars(q).has_subtype(q.words(me.source).subtype(Subtype::Warrior))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_dealt_damage(an_opponent_combat_damage_by_a_warrior),
        effects::draw_a_card_and_lose_1_life,
        "Whenever your opponents are dealt combat damage, if any of that damage was dealt by a Warrior, you draw a card and you lose 1 life.",
    )
    .once_per_batch()],
    ..oracle::MINDBLADE_RENDER
};
