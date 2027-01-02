use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

fn enchanted_permanent_if_creature(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far) && so_far.is(CardType::Creature)
}

fn enchanted_permanent_if_equipment(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far) && so_far.has_subtype(q.words(source).subtype(Subtype::Equipment))
}

/// "It has 'Equipped creature gets +1/+1 and has trample.'" (CR 613.1f): the quoted ability is the Equipment's own, its two
/// parts given as its two abilities.
fn have_the_equipped_creature_bonus(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::has_delayed_ability::<0>(view, source, chars);
    statics::has_delayed_ability::<1>(view, source, chars);
}

const GRANTED: &str = "Equipped creature gets +1/+1 and has trample.";
const CREATURE: &str = "As long as enchanted permanent is a creature, it gets +1/+1 and has trample.";

/// Enchant permanent: an Equipment that is also a creature has both.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this Aura enters, draw a card.")],
    statics: &[
        static_ability(Layer::Ability, enchanted_permanent_if_creature, statics::have_trample, CREATURE),
        static_ability(Layer::PtModify, enchanted_permanent_if_creature, statics::plus_pt::<1, 1>, CREATURE).continues(),
        static_ability(
            Layer::Ability,
            enchanted_permanent_if_equipment,
            have_the_equipped_creature_bonus,
            "As long as enchanted permanent is an Equipment, it has \"Equipped creature gets +1/+1 and has trample.\"",
        ),
    ],
    delayed: &[
        granted_static_ability(Layer::PtModify, attach::attached_object, statics::plus_pt::<1, 1>, GRANTED),
        granted_static_ability(Layer::Ability, attach::attached_object, statics::have_trample, GRANTED),
    ],
    ..oracle::RUNE_OF_MIGHT
};
