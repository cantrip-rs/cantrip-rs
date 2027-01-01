use cantrip_api::*;
use cantrip_mechanics::{choose, effects, graveyards, pump, select, targets, triggers};
use cantrip_oracle as oracle;

/// "Another card": not this one, nor the card it became as it died (CR 400.7e, 731.3c).
fn another_card(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    let this = q.found_all_after_move(choice.source);
    Verdict::each(choice, |card| card != choice.source && !this.contains(&card))
}

/// One other card, taken if there is one.
const ANOTHER_CARD: Selection = Selection::of(select::as_many_as_can(1), &[select::part(&(another_card as SelectFn), 0, "other than this one")]);

/// "Exile another card from a graveyard. When you do, ..." (CR 701.13a, 603.12): from any player's graveyard, chosen as this
/// resolves and not targeted. The reflexive ability triggers only if a card was exiled, and carries its mana value as it is in
/// exile (CR 202.3).
fn exile_another_card_from_a_graveyard(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let cards = graveyards::cards_in_graveyards(g.state()).collect();
    let chosen = choose::select(g, you, item.object, Purpose::Exile, cards, ANOTHER_CARD)?;
    let Some(&card) = chosen.first() else { return Ok(()) };
    let exiled = g.exile(card);
    if g.obj(exiled).zone.is(ZoneKind::Exile) {
        let x = g.mana_value(exiled);
        let this = g.card_id(&CARD);
        g.reflexive_trigger_counted(item.object, you, AbilityRef::delayed(this, 0), Target::None, x);
    }
    Ok(())
}

/// "Remove X counters from target permanent" (CR 122.1, 608.2d, 609.3): the controller says which, one counter at a time, and is
/// asked only while it could matter: not when all of them come off, nor when one kind is left. They come off together.
fn remove_x_counters(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    let mut x = item.x as i32;
    let on = |g: &dyn Game, kind| g.obj(permanent).counters(kind);
    let mut kinds: Vec<(CounterKind, i32)> = CounterKind::ALL.iter().map(|&kind| (kind, 0)).filter(|&(kind, _)| on(g, kind) > 0 && g.can_remove_counters(permanent, kind)).collect();
    if x >= kinds.iter().map(|&(kind, _)| on(g, kind)).sum() {
        instruction(g, |g| {
            effects::remove_all_counters(g, permanent);
        });
        return Ok(());
    }
    while x > 0 {
        let open: Vec<usize> = (0..kinds.len()).filter(|&i| kinds[i].1 < on(g, kinds[i].0)).collect();
        let (i, n) = match open[..] {
            [only] => (only, x),
            _ => (open[choose::one_of(g, item.controller, item.object, open.iter().map(|&i| Label::Counter(kinds[i].0)).collect())? as usize], 1),
        };
        kinds[i].1 += n;
        x -= n;
    }
    instruction(g, |g| {
        for (kind, off) in kinds {
            g.remove_counters(permanent, kind, off);
        }
    });
    Ok(())
}

/// "Target creature an opponent controls gets -X/-X until end of turn" (CR 611.2a).
fn target_gets_minus_x(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    pump(g, item.object, creature, -(item.x as i32), -(item.x as i32));
    Ok(())
}

/// "Choose one" and the target (CR 700.2b, 603.3c): chosen as the reflexive ability goes on the stack, after the exile.
static MODAL: ModalDef = modes(&[
    mode(remove_x_counters, "Remove X counters from target permanent, where X is the mana value of the exiled card.").targets(&[targets::PERMANENT]),
    mode(target_gets_minus_x, "Target creature an opponent controls gets -X/-X until end of turn, where X is the mana value of the exiled card.")
        .targets(&[targets::CREATURE_AN_OPPONENT_CONTROLS]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        triggers::THIS_ENTERS_OR_DIES,
        exile_another_card_from_a_graveyard,
        "When this creature enters or dies, exile another card from a graveyard. When you do, choose one \u{2014}\n\u{2022} Remove X counters from target permanent, where X is the mana value of the exiled card.\n\u{2022} Target creature an opponent controls gets -X/-X until end of turn, where X is the mana value of the exiled card.",
    )],
    delayed: &[modal_delayed_trigger(
        &MODAL,
        "When you do, choose one \u{2014}\n\u{2022} Remove X counters from target permanent, where X is the mana value of the exiled card.\n\u{2022} Target creature an opponent controls gets -X/-X until end of turn, where X is the mana value of the exiled card.",
    )],
    ..oracle::CEMETERY_DESECRATOR
};
