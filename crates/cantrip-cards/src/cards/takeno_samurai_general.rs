use cantrip_api::*;
use cantrip_mechanics::bushido;
use cantrip_oracle as oracle;

/// "Each other Samurai creature you control" (CR 109.5): not Takeno, and Samurai read through its words (CR 612).
fn your_other_samurai_creatures(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    affected != source
        && q.controller(affected) == q.controller(source)
        && so_far.is(CardType::Creature)
        && so_far.has_subtype(q.words(source).subtype(Subtype::Samurai))
}

/// "+1/+1 for each point of bushido it has" (CR 613.4c): each creature its own bushido, as layer 6 has left its abilities, so one
/// given counts and one lost doesn't (CR 613.1f).
fn plus_its_bushido(q: &dyn LayerQuery, _: ObjectId, creature: ObjectId, chars: &mut Chars) {
    let points = bushido::points(q.cards(), q.state(), creature, chars) as i32;
    chars.power = chars.power.map(|v| v + points);
    chars.toughness = chars.toughness.map(|v| v + points);
}

pub static CARD: CardDef = CardDef {
    abilities: &[bushido::trigger::<2>("Bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)")],
    statics: &[static_ability_for_each(Layer::PtModify, your_other_samurai_creatures, plus_its_bushido,
        "Each other Samurai creature you control gets +1/+1 for each point of bushido it has.")],
    ..oracle::TAKENO_SAMURAI_GENERAL
};
