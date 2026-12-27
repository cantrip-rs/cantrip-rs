use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{prevention, statics};
use cantrip_oracle as oracle;

/// "As long as you have 30 or more life, equipped creature ..." (CR 604.2): the creature this is attached to, while this Equipment's
/// controller has that much. Lifelink's gain comes with the damage it is gained for, so damage dealt at that time is not prevented,
/// and the creature is indestructible before state-based actions are checked (the ruling of 2024-07-05).
fn equipped_creature_with_your_life_at_least_30(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    attached_object(q, source, affected, so_far) && q.state().player(q.controller(source)).life >= 30
}

/// "... and has indestructible and 'Prevent all damage that would be dealt to this creature'" (CR 613.1f): the prevention is the
/// creature's own ability, which it can lose.
fn have_indestructible_and_the_prevention(q: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    statics::have_indestructible(q, source, chars);
    statics::grant_delayed_ability(q, source, chars);
}

pub static CARD: CardDef = CardDef {
    abilities: &[equip(mana("{W}{W}"), "Equip {W}{W}")],
    delayed: &[given_prevention(prevention::ALL_DAMAGE_TO_THIS, "Prevent all damage that would be dealt to this creature.")],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_lifelink, "Equipped creature has lifelink."),
        static_ability(
            Layer::Ability,
            equipped_creature_with_your_life_at_least_30,
            have_indestructible_and_the_prevention,
            "As long as you have 30 or more life, equipped creature has indestructible and \"Prevent all damage that would be dealt to this creature.\"",
        ),
        static_ability(Layer::PtModify, equipped_creature_with_your_life_at_least_30, statics::plus_pt::<5, 5>, "As long as you have 30 or more life, equipped creature gets +5/+5.").continues(),
    ],
    ..oracle::CADUCEUS_STAFF_OF_HERMES
};
