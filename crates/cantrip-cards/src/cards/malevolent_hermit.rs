use cantrip_api::*;
use cantrip_mechanics::replacements::EXILE_INSTEAD_OF_GRAVEYARD;
use cantrip_mechanics::{disturb, effects, statics, targets};
use cantrip_oracle as oracle;

/// "Noncreature spells you control" (CR 112.1, 613.1f): a spell on the stack, not an ability (which has no card types), that is no
/// creature spell whatever other types it has, controlled by this creature's controller.
fn your_noncreature_spells(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    statics::your_spells_of_types::<{ statics::ANY_SPELL }>(q, source, affected, so_far) && !so_far.is(CardType::Creature)
}

pub static BACK: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_noncreature_spells,
        statics::cant_be_countered,
        "Noncreature spells you control can't be countered.",
    )
    .everywhere()],
    replacements: &[EXILE_INSTEAD_OF_GRAVEYARD],
    ..oracle::BENEVOLENT_GEIST
};

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{U}").and(SACRIFICE_THIS),
        effects::counter_first_target_unless_pays::<3>,
        "{U}, Sacrifice this creature: Counter target noncreature spell unless its controller pays {3}.",
    )
    .targets(&[targets::NONCREATURE_SPELL])],
    ways: &[disturb::way(cost("{2}{U}"), "Disturb {2}{U}")],
    back: Some(&BACK),
    ..oracle::MALEVOLENT_HERMIT
};
