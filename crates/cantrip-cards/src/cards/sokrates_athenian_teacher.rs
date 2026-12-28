use cantrip_api::*;
use cantrip_mechanics::{effects, statics, targets};
use cantrip_oracle as oracle;

/// "If this creature would deal combat damage to a player" (CR 615.1): the creature that has the ability.
fn its_combat_damage_to_a_player(_: &dyn Query, asker: &Asker, d: &DamageEvent) -> bool {
    d.combat && d.source == asker.source && matches!(d.target, Target::Player(_))
}

/// "This creature's controller and that player each draw half that many cards, rounded down." (CR 615.5, 121.2c): the active player first,
/// and a player who is both draws twice (Diviner Spirit's ruling on the same words). "That many" is all the damage dealt to that player at
/// one time (CR 615.13). Damage that can't be prevented is dealt, and they draw all the same (CR 615.12).
fn both_draw_half_that_many(g: &mut dyn Game, asker: &Asker, damage: &[Replaced]) -> Vec<Together> {
    let players: Vec<PlayerId> = g.state().apnap().collect();
    for that_player in players {
        let dealt_to_them = |part: &Replaced| match part.before {
            Proposal::Damage(d) if d.target == Target::Player(that_player) => d.amount,
            _ => 0,
        };
        let half = damage.iter().map(dealt_to_them).sum::<u32>() / 2;
        if half == 0 {
            continue;
        }
        if that_player == asker.controller {
            g.draw(that_player, 2 * half);
        } else {
            effects::you_and_player_each_draw(g, asker.controller, that_player, half);
        }
    }
    Vec::new()
}

/// "Until end of turn, target creature gains ..." (CR 611.2c, 113.10): the ability is the creature's own.
fn sokratic_dialogue(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.add_effect(item.object, creature, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(Layer::Ability, statics::itself_while_untapped, statics::have_hexproof, "Sokrates has hexproof as long as it's untapped.")],
    abilities: &[ability(
        TAP,
        sokratic_dialogue,
        "Sokratic Dialogue \u{2014} {T}: Until end of turn, target creature gains \"If this creature would deal combat damage to a player, prevent that damage. This creature's controller and that player each draw half that many cards, rounded down.\"",
    )
    .targets(&[targets::CREATURE])],
    delayed: &[given_prevention(
        PreventionDef {
            hint: "prevents its combat damage to a player; both players draw half that many cards",
            applies: its_combat_damage_to_a_player,
            amount: PreventionAmount::All,
            then: Some(both_draw_half_that_many),
        },
        "If this creature would deal combat damage to a player, prevent that damage. This creature's controller and that player each draw half that many cards, rounded down.",
    )],
    ..oracle::SOKRATES_ATHENIAN_TEACHER
};
