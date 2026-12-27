use cantrip_api::*;
use cantrip_mechanics::{devoid, effects, targets};
use cantrip_oracle as oracle;

/// "Exile target land creature" (CR 115.1, 205.2): a permanent that is both a land and a creature as the layers have it.
fn land_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    matches!(t, Target::Object(id) if targets::permanent(q, id) && { let c = q.chars(id); c.is(CardType::Land) && c.is(CardType::Creature) })
}

static MODAL: ModalDef = modes(&[
    mode(effects::exile_first_target, "Exile target land creature.").targets(&[target(land_creature)]),
    mode(effects::damage_first_target::<4>, "Consuming Sinkhole deals 4 damage to target player or planeswalker.")
        .targets(&[targets::PLAYER_OR_PLANESWALKER]),
]);

pub static CARD: CardDef = CardDef {
    colors: devoid::COLORS,
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    ..oracle::CONSUMING_SINKHOLE
};
