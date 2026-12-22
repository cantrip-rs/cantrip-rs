use cantrip_api::*;
use cantrip_mechanics::{damage_target, effects, embalm, targets, triggers};
use cantrip_oracle as oracle;

/// "When you do, this creature deals damage equal to that creature's power to any target" (CR 120.3, 603.12): the damage is dealt
/// by this creature as it last existed if it has left (CR 608.2h), in the amount the reflexive ability carries, to the target
/// chosen as it goes on the stack: a creature, player, planeswalker or battle (CR 115.4).
fn deal_damage_equal_to_its_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    damage_target(g, item, 0, item.x as u32);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::may_sacrifice_another_creature_when_you_do_with_its_power,
            "When this creature enters, you may sacrifice another creature. When you do, this creature deals damage equal to that creature's power to any target.",
        ),
        embalm::ability(mana("{5}{R}"), "Embalm {5}{R} ({5}{R}, Exile this card from your graveyard: Create a token that's a copy of it, except it's a white Zombie Manticore with no mana cost. Embalm only as a sorcery.)"),
    ],
    delayed: &[delayed_trigger(
        deal_damage_equal_to_its_power,
        "When you do, this creature deals damage equal to that creature's power to any target.",
    )
    .targets(&[targets::ANY])],
    ..oracle::HEART_PIERCER_MANTICORE
};
