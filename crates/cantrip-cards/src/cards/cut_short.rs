use cantrip_api::*;
use cantrip_mechanics::effects;
use cantrip_oracle as oracle;

/// "Target planeswalker that was activated this turn or tapped creature" (CR 115.1, 606.3): a creature that is tapped, or a planeswalker
/// one of whose abilities, loyalty or not, was activated this turn, by whoever controlled it then. It is read from the turn's
/// activations, so an ability the planeswalker has since lost, or one that was countered or is still on the stack, counts (the rulings).
fn activated_planeswalker_or_tapped_creature(q: &dyn Query, _: &Asker, t: Target) -> bool {
    let Target::Object(id) = t else { return false };
    if !q.is_on_battlefield(id) {
        return false;
    }
    let chars = q.chars(id);
    let activated = || q.history().select(EventQuery::kind(EventMask::ABILITY_ACTIVATED).object(id).this_turn()).next().is_some();
    (chars.is(CardType::Creature) && q.obj(id).tapped) || (chars.is(CardType::Planeswalker) && activated())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(activated_planeswalker_or_tapped_creature)], effects::destroy_first_target),
    ..oracle::CUT_SHORT
};
