use cantrip_api::*;
use cantrip_mechanics::{disguise, statics};
use cantrip_oracle as oracle;

/// "Until end of turn, you may look at face-down creatures you don't control any time." (CR 611.2a, 708.5): the player is
/// given the play rule for the turn, as an effect of the resolved ability. It is the player's, so it outlasts the Laundry
/// leaving the battlefield; once the turn ends they can no longer look (the ruling).
fn look_at_face_down_creatures_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let card = item.ability.card;
    instruction(g, |g| g.add_effect(item.object, item.object, EffectKind::PlayerPlayRule(AbilityRef::delayed(card, 0)), Duration::EndOfTurn));
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        Cost::mana(mana("{2}")),
        look_at_face_down_creatures_until_end_of_turn,
        "{2}: Until end of turn, you may look at face-down creatures you don't control any time.",
    )],
    delayed: &[granted_play_rule(
        PlayRule::LookAtFaceDown(statics::creature_you_dont_control),
        "You may look at face-down creatures you don't control any time.",
    )],
    ways: &[disguise::way(Cost::mana(mana("{5}")), "Disguise {5}")],
    ..oracle::LUMBERING_LAUNDRY
};
