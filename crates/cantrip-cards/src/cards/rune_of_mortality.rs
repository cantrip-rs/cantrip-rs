use cantrip_api::*;
use cantrip_mechanics::{attach, effects, statics, targets, triggers};
use cantrip_oracle as oracle;

fn enchanted_permanent_if_creature(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far) && so_far.is(CardType::Creature)
}

fn enchanted_permanent_if_equipment(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attach::attached_object(q, source, affected, so_far) && so_far.has_subtype(q.words(source).subtype(Subtype::Equipment))
}

/// Enchant permanent: an Equipment that is also a creature has both.
pub static CARD: CardDef = CardDef {
    enchant: Some(targets::PERMANENT),
    abilities: &[triggered(triggers::THIS_ENTERS, |g, item| effects::draw(g, item, 1), "When this Aura enters, draw a card.")],
    statics: &[
        static_ability(Layer::Ability, enchanted_permanent_if_creature, statics::have_deathtouch, "As long as enchanted permanent is a creature, it has deathtouch."),
        static_ability(
            Layer::Ability,
            enchanted_permanent_if_equipment,
            statics::has_delayed_ability::<0>,
            "As long as enchanted permanent is an Equipment, it has \"Equipped creature has deathtouch.\"",
        ),
    ],
    delayed: &[granted_static_ability(Layer::Ability, attach::attached_object, statics::have_deathtouch, "Equipped creature has deathtouch.")],
    ..oracle::RUNE_OF_MORTALITY
};
