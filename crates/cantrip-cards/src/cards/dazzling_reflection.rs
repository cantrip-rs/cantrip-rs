use cantrip_api::*;
use cantrip_mechanics::{prevention, targets};
use cantrip_oracle as oracle;

/// "You gain life equal to target creature's power." (CR 608.2h): the power as this resolves; a negative one gains nothing
/// (CR 107.1b). "The next time that creature would deal damage this turn, prevent that damage." (CR 615.1, 615.8): one damage
/// event, whoever it is dealt to, all of it, once.
fn reflect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    let power = g.chars(creature).power.unwrap_or(0).max(0);
    g.gain_life(item.controller, power);
    g.end_sentence();
    g.add_effect(
        item.object,
        creature,
        EffectKind::Prevention { card: item.ability.card, index: 0, to: Target::None, shield: Shield::NextTime },
        Duration::EndOfTurn,
    );
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[targets::CREATURE], reflect),
    granted_preventions: &[GrantedPreventionDef {
        hint: "prevents the next damage dealt by that creature",
        text: "The next time that creature would deal damage this turn, prevent that damage.",
        ..prevention::DAMAGE_DEALT_BY
    }],
    ..oracle::DAZZLING_REFLECTION
};
