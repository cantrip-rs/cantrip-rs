use cantrip_api::*;
use cantrip_mechanics::{targets, tokens, triggers, your_turn};
use cantrip_oracle as oracle;

/// "Target opponent gains control of Yes Man. When they do, ..." (CR 608.2b, 611.2a, 603.12): the reflexive ability is made
/// only if the opponent gained control, as `gain_control` answers: nothing for a Yes Man that has left the battlefield (the ruling).
/// An opponent who already controls it gains control of it again (the rulings of Captivating Glance and Bazaar Trader).
fn opponent_gains_control(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(opponent) = targets::player(g, item, 0) else { return Ok(()) };
    if g.gain_control(item.object, item.object, opponent, Duration::Indefinite) {
        g.reflexive_trigger(item.object, item.controller, AbilityRef::delayed(item.ability.card, 0), Target::None);
    }
    Ok(())
}

/// "You draw two cards and put a quest counter on Yes Man." (CR 121.1, 122.1, 400.7): "you" is the player who activated the
/// ability; the counter goes on Yes Man while it is still on the battlefield, under its new controller.
fn draw_two_and_quest(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.draw(item.controller, 2);
    g.end_sentence();
    if g.is_on_battlefield(item.object) {
        g.add_counters(item.object, CounterKind::Quest, 1);
    }
    Ok(())
}

/// "When Yes Man leaves the battlefield, its owner creates a tapped 1/1 white Soldier creature token for each quest counter on
/// it." (CR 603.10a, 111.2): the counters it last had, all the tokens at once, under its owner's control.
fn owner_creates_soldiers(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let yes_man = g.obj(item.object);
    let (owner, count) = (yes_man.owner, yes_man.counters(CounterKind::Quest).max(0) as u32);
    tokens::create_tapped(g, owner, &tokens::SOLDIER, count)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            TAP,
            opponent_gains_control,
            "{T}: Target opponent gains control of Yes Man. When they do, you draw two cards and put a quest counter on Yes Man. Activate only during your turn.",
        )
        .targets(&[targets::OPPONENT])
        .condition(your_turn),
        triggered(
            triggers::THIS_LEAVES,
            owner_creates_soldiers,
            "Wild Card \u{2014} When Yes Man leaves the battlefield, its owner creates a tapped 1/1 white Soldier creature token for each quest counter on it.",
        ),
    ],
    delayed: &[delayed_trigger(draw_two_and_quest, "When they do, you draw two cards and put a quest counter on Yes Man.")],
    ..oracle::YES_MAN_PERSONAL_SECURITRON
};

pub static EXTRA: &[&CardDef] = &[&tokens::SOLDIER];
