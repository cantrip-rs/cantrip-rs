use cantrip_api::*;
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Creature spells" (CR 113.6): every creature spell on the stack, whoever controls it.
fn creature_spells(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::spells(q, source, affected, so_far) && so_far.is(CardType::Creature)
}

/// "If this card is in your opening hand, you may begin the game with it on the battlefield" (CR 103.6a) is the Leylines' shared
/// action; "Creature spells can't be countered" (CR 101.2, 113.6).
pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, creature_spells, statics::cant_be_countered, "Creature spells can't be countered.").everywhere()],
    opening_hand: Some(statics::BEGIN_ON_THE_BATTLEFIELD),
    ..oracle::LEYLINE_OF_LIFEFORCE
};
