use cantrip_api::*;
use cantrip_mechanics::{lands, targets, tokens};
use cantrip_oracle as oracle;

/// "Whenever Bill Ferny becomes blocked" (CR 509.3c): once for the combat, however many creatures block it.
fn this_becomes_blocked(_: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::BecameBlocked { attacker, .. } if *attacker == me.source => Fired::PLAIN,
        _ => None,
    }
}

/// "Target opponent gains control of target Horse you control. If they do, remove Bill Ferny from combat and create three Treasure
/// tokens." (CR 608.2c, 506.4): with either target illegal, or the Horse staying where it is, nothing follows.
fn sell_a_horse(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let (Some(opponent), Some(horse)) = (targets::player(g, item, 0), targets::object(g, item, 1)) else { return Ok(()) };
    let they_do = g.gain_control(item.object, horse, opponent, Duration::Indefinite);
    g.end_sentence();
    if they_do {
        g.remove_from_combat(item.object);
        tokens::create(g, item.controller, &tokens::TREASURE, 3)?;
    }
    Ok(())
}

static MODES: ModalDef = modes(&[
    mode(tokens::create_a_treasure, "Create a Treasure token."),
    mode(sell_a_horse, "Target opponent gains control of target Horse you control. If they do, remove Bill Ferny from combat and create three Treasure tokens.").targets(&[
        targets::OPPONENT.labelled("Opponent who gains control of the Horse"),
        target(targets::permanent_of_subtype_you_control::<{ lands::sub(Subtype::Horse) }>).labelled("Horse you control for that opponent to gain control of"),
    ]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        when_asked(EventMask::BECAME_BLOCKED, this_becomes_blocked),
        &MODES,
        "Whenever Bill Ferny becomes blocked, choose one \u{2014}\n\u{2022} Create a Treasure token.\n\u{2022} Target opponent gains control of target Horse you control. If they do, remove Bill Ferny from combat and create three Treasure tokens.",
    )],
    ..oracle::BILL_FERNY_BREE_SWINDLER
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
