use cantrip_api::*;
use cantrip_mechanics::{choose, effects, select, tokens, triggers};
use cantrip_oracle as oracle;

const BELIEVE: u8 = 0;
const DOUBT: u8 = 1;

/// "As this creature enters, choose Believe or Doubt." (CR 614.12a, 607.2f)
fn enters(g: &mut dyn Game, entering: &mut Entering) -> Result<(), Suspend> {
    choose::option_as_enters(g, entering, &CARD, 0..2)
}

/// "• Believe — Whenever a nontoken creature you control dies" (CR 603.10a), this one among them, and only while Believe was chosen.
fn believe(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(BELIEVE)).then(|| triggers::nontoken_creature_you_control_dies(q, me, event)).flatten()
}

/// "• Doubt — At the beginning of your end step" (CR 513.1), and only while Doubt was chosen.
fn doubt(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    (choose::chosen_option(q, me, &CARD) == Some(DOUBT)).then(|| triggers::your_end_step(q, me, event)).flatten()
}

/// "You may return a nonland permanent you own to your hand. If you do, draw a card." (CR 108.3, 608.2c): one you own, whoever controls
/// it, a token too, chosen as this resolves. Nothing drawn if none was chosen; one that a replacement
/// sends elsewhere, a commander to the command zone (CR 903.9b), still draws, as "if you do" asks only what you chose (CR 118.12).
fn return_one_you_own(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let owned: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&id| g.obj(id).owner == you && !g.chars(id).is(CardType::Land)).collect();
    let rule = select::cards(select::up_to(1)).called("nonland permanent you own");
    let chosen = choose::select(g, you, item.object, Purpose::ReturnToHand, owned, rule)?;
    if !chosen.is_empty() {
        g.return_to_hand(&chosen);
        g.end_sentence();
        effects::draw(g, item, 1)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(enters),
    labels: &["Believe", "Doubt"],
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, believe),
            tokens::create_a_horror_enchantment,
            "Believe \u{2014} Whenever a nontoken creature you control dies, create a 2/2 black Horror enchantment creature token.",
        ),
        triggered(
            when_asked(EventMask::STEP_BEGAN, doubt),
            return_one_you_own,
            "Doubt \u{2014} At the beginning of your end step, you may return a nonland permanent you own to your hand. If you do, draw a card.",
        ),
    ],
    ..oracle::PHENOMENON_INVESTIGATORS
};

pub static EXTRA: &[&CardDef] = &[&tokens::HORROR_ENCHANTMENT];
