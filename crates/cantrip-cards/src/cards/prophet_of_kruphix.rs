use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Untap all creatures and lands you control during each other player's untap step" (CR 502.3, 611.3a): every creature and land
/// its controller controls untaps in each other player's untap step, as that player's permanents untap, and no one chooses what.
fn creatures_and_lands_you_control(q: &dyn Query, asker: &Asker, object: ObjectId) -> bool {
    let chars = q.chars(object);
    (chars.is(CardType::Creature) || chars.is(CardType::Land)) && q.obj(object).controller == asker.controller
}

/// "You may cast creature spells as though they had flash" (CR 702.8a, 601.3): each creature spell its controller casts, from
/// whatever zone, judged as the card that would be cast; a noncreature spell is not affected and no opponent's spell is.
fn creature_spells_you_cast(q: &dyn Query, asker: &Asker, card: ObjectId, caster: PlayerId) -> bool {
    caster == asker.controller && q.chars(card).is(CardType::Creature)
}

pub static CARD: CardDef = CardDef {
    flash_rules: &[creature_spells_you_cast],
    untap_in_others_untap_steps: &[creatures_and_lands_you_control],
    ..oracle::PROPHET_OF_KRUPHIX
};
