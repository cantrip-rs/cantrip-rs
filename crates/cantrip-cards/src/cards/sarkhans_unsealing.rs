use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever you cast a creature spell with power [least..most]" (CR 601.2i, 603.2): its power as the spell is on the stack
/// when its casting is finished (the ruling), so nothing it enters with counts.
fn creature_spell_you_cast_with_power(q: &dyn Query, asker: &Asker, event: &Event, wanted: impl Fn(i32) -> bool) -> Option<Fired> {
    let fired = triggers::creature_spell_you_cast(q, asker, event)?;
    let Event::SpellCast { spell, .. } = event else { return None };
    q.chars(*spell).power.is_some_and(wanted).then_some(fired)
}

fn power_four_to_six(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    creature_spell_you_cast_with_power(q, asker, event, |power| (4..=6).contains(&power))
}

fn power_seven_or_greater(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    creature_spell_you_cast_with_power(q, asker, event, |power| power >= 7)
}

/// "This enchantment deals 4 damage to each opponent and each creature and planeswalker they control." (CR 120.2)
fn four_to_each_opponent_and_their_things(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::damage_each_opponent_and_each_creature_and_planeswalker_they_control(g, item, 4);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::SPELL_CAST, power_four_to_six),
            effects::damage_first_target::<4>,
            "Whenever you cast a creature spell with power 4, 5, or 6, this enchantment deals 4 damage to any target.",
        )
        .targets(&[targets::ANY]),
        triggered(
            when_asked(EventMask::SPELL_CAST, power_seven_or_greater),
            four_to_each_opponent_and_their_things,
            "Whenever you cast a creature spell with power 7 or greater, this enchantment deals 4 damage to each opponent and each creature and planeswalker they control.",
        ),
    ],
    ..oracle::SARKHANS_UNSEALING
};
