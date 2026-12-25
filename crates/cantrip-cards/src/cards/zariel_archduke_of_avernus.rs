use cantrip_api::*;
use cantrip_mechanics::{effects, history::first_combat_phase_of_the_turn, targets, tokens};
use cantrip_oracle as oracle;

/// 0: "Create a 1/1 red Devil creature token with ..."
fn make_devil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::DEVIL, 1)?;
    Ok(())
}

/// \u{2212}6: "You get an emblem with ..." (CR 114.1).
fn emblem(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_emblem(g, item.controller, &EMBLEM);
    Ok(())
}

/// "At the end of the first combat phase on your turn" (CR 511.2, 603.2): the end of combat step began in the first combat phase of
/// its controller's turn, so the additional phase this makes triggers it no more.
fn end_of_your_first_combat_phase(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::StepBegan { step: Step::EndOfCombat } if q.state().turn.active == me.controller && first_combat_phase_of_the_turn(q, me) => {
            Fired::PLAIN
        }
        _ => None,
    }
}

pub static EMBLEM: CardDef = CardDef {
    name: "Zariel, Archduke of Avernus emblem",
    has_cost: false,
    abilities: &[triggered(
        when_asked(EventMask::STEP_BEGAN, end_of_your_first_combat_phase),
        effects::untap_targets_and_add_a_combat_phase,
        "At the end of the first combat phase on your turn, untap target creature you control. After this phase, there is an additional combat phase.",
    )
    .targets(&[targets::CREATURE_YOU_CONTROL])],
    text: "At the end of the first combat phase on your turn, untap target creature you control. After this phase, there is an additional combat phase.",
    ..CardDef::BLANK
};

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(loyalty(1), effects::creatures_you_control_get_and_gain::<1, 0, { Keywords::of(&[Keyword::Haste]).0 }>, "+1: Creatures you control get +1/+0 and gain haste until end of turn."),
        ability(loyalty(0), make_devil, "0: Create a 1/1 red Devil creature token with \"When this token dies, it deals 1 damage to any target.\""),
        ability(
            loyalty(-6),
            emblem,
            "\u{2212}6: You get an emblem with \"At the end of the first combat phase on your turn, untap target creature you control. After this phase, there is an additional combat phase.\"",
        ),
    ],
    ..oracle::ZARIEL_ARCHDUKE_OF_AVERNUS
};

pub static EXTRA: &[&CardDef] = &[&tokens::DEVIL, &EMBLEM];
