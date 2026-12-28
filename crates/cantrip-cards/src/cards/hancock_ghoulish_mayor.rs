use cantrip_api::*;
use cantrip_mechanics::undying;
use cantrip_oracle as oracle;

/// "Each other creature you control that's a Zombie or Mutant" (CR 205.3m, 612.2): the creature types read through the words
/// of this card's text.
fn other_zombies_and_mutants_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    affected != source
        && so_far.is(CardType::Creature)
        && (so_far.has_subtype(words.subtype(Subtype::Zombie)) || so_far.has_subtype(words.subtype(Subtype::Mutant)))
        && q.state().obj(affected).controller == q.state().obj(source).controller
}

/// "+X/+X, where X is the number of counters on Hancock" (CR 613.4c, 122.1): counters of every kind, counted each time the
/// layer is.
fn plus_x_x_per_counter_on_this(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let x = q.state().obj(source).counters_in_all();
    chars.power = chars.power.map(|v| v + x);
    chars.toughness = chars.toughness.map(|v| v + x);
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::PtModify,
        other_zombies_and_mutants_you_control,
        plus_x_x_per_counter_on_this,
        "Each other creature you control that's a Zombie or Mutant gets +X/+X, where X is the number of counters on Hancock.",
    )],
    abilities: &[undying::trigger("Undying (When this creature dies, if it had no +1/+1 counters on it, return it to the battlefield under its owner's control with a +1/+1 counter on it.)")],
    ..oracle::HANCOCK_GHOULISH_MAYOR
};
