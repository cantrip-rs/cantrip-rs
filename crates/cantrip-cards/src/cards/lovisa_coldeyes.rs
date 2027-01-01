use cantrip_api::*;
use cantrip_mechanics::statics::{have_haste, plus_pt};
use cantrip_oracle as oracle;

/// "Each creature that's a Barbarian, a Warrior, or a Berserker" (CR 205.3m, 612.2): anyone's, once whatever number of the three
/// it is, the words read through this card's text.
fn barbarians_warriors_and_berserkers(q: &dyn LayerQuery, source: ObjectId, _: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    so_far.is(CardType::Creature)
        && [Subtype::Barbarian, Subtype::Warrior, Subtype::Berserker].into_iter().any(|t| so_far.has_subtype(words.subtype(t)))
}

const TEXT: &str = "Each creature that's a Barbarian, a Warrior, or a Berserker gets +2/+2 and has haste.";

pub static CARD: CardDef = CardDef {
    statics: &[
        static_ability(Layer::Ability, barbarians_warriors_and_berserkers, have_haste, TEXT),
        static_ability(Layer::PtModify, barbarians_warriors_and_berserkers, plus_pt::<2, 2>, TEXT).continues(),
    ],
    ..oracle::LOVISA_COLDEYES
};
