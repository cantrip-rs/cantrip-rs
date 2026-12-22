use cantrip_api::*;
use cantrip_mechanics::{choose, effects, party, targets, triggers};
use cantrip_oracle as oracle;

/// "Until your next turn, it can't attack or block, and its activated abilities can't be activated" (CR 508.1c, 509.1b, 602.5,
/// 611.2a): mana abilities included. It lasts whatever becomes of Linvala or of the party (the rulings). Nothing if the target is
/// no longer legal (CR 608.2b).
fn shut_down(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let until = Duration::UntilNextTurnOf(item.controller);
    instruction(g, |g| {
        g.add_effect(item.object, permanent, EffectKind::CantAttack, until);
        g.add_effect(item.object, permanent, EffectKind::CantBlock, until);
        g.add_effect(item.object, permanent, EffectKind::CantActivateAbilities, until);
    });
    Ok(())
}

/// "Choose hexproof or indestructible. Creatures you control gain that ability until end of turn" (CR 608.2d, 611.2c): the
/// choice is made as the ability resolves, and the creatures are those its controller controls then.
fn creatures_gain_hexproof_or_indestructible(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = choose::option(g, item.controller, item.object, item.ability.card, 0..2)?;
    let keyword = if chosen == 0 { Keyword::Hexproof } else { Keyword::Indestructible };
    effects::creatures_you_control_gain(g, item, &[keyword]);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    labels: &["Hexproof", "Indestructible"],
    abilities: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            shut_down,
            "At the beginning of combat on your turn, if you have a full party, choose target nonland permanent an opponent controls. Until your next turn, it can't attack or block, and its activated abilities can't be activated.",
        )
        .targets(&[targets::NONLAND_PERMANENT_AN_OPPONENT_CONTROLS])
        .condition(party::you_have_a_full_party),
        ability(
            SACRIFICE_THIS,
            creatures_gain_hexproof_or_indestructible,
            "Sacrifice Linvala: Choose hexproof or indestructible. Creatures you control gain that ability until end of turn.",
        ),
    ],
    ..oracle::LINVALA_SHIELD_OF_SEA_GATE
};
