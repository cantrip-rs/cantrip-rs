use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object_during_your_turn, equip, equip_quality};
use cantrip_mechanics::{effects, lands, statics, targets, triggers};
use cantrip_oracle as oracle;

/// "During your turn, equipped creature ... can't be blocked." (CR 509.1b): no "has", so a rule of the Ring's, not an ability
/// the creature gains (CR 113.1a); "you" is the Ring's controller.
fn equipped_creature_cant_be_blocked_during_your_turn(q: &dyn Query, source: ObjectId, _: ObjectId, attacker: ObjectId) -> bool {
    q.state().turn.active != q.controller(source) || q.obj(source).attached_to != Some(attacker)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::EQUIPPED_CREATURE_ATTACKS_ALONE,
            effects::draw_a_card_and_lose_1_life,
            "Whenever equipped creature attacks alone, you draw a card and you lose 1 life.",
        ),
        equip_quality(mana("{1}"), &[target(targets::creature_of_subtype_you_control::<{ lands::sub(Subtype::Halfling) }>)], "Equip Halfling {1}"),
        equip(mana("{4}"), "Equip {4}"),
    ],
    statics: &[static_ability(Layer::Ability, attached_object_during_your_turn, statics::have_hexproof, "During your turn, equipped creature has hexproof.")],
    block_rules: &[equipped_creature_cant_be_blocked_during_your_turn],
    ..oracle::BILBOS_RING
};
