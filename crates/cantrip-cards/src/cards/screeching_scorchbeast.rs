use cantrip_api::*;
use cantrip_mechanics::history::done_this_turn;
use cantrip_mechanics::{effects, rad, tokens, triggers};
use cantrip_oracle as oracle;

/// The 2/2 black Zombie Mutant creature token (CR 111.4). No other card makes it yet.
pub static ZOMBIE_MUTANT: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Black)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(2),
    toughness: Some(2),
    ..token!(Zombie Mutant)
};

const CREATE_ONCE: Question = Question::new("CreateTokens", "create that many 2/2 black Zombie Mutant tokens?", "One for each nonland card milled  \u{b7}  only once each turn", "Create", "Don't create");

/// "Whenever one or more nonland cards are milled" (CR 701.17a, 603.2c) - the shared matcher, the cards of one batch one
/// triggering that adds them up - and nothing once its controller has created tokens with it this turn (CR 603.2h).
fn nonland_milled_unless_done(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if done_this_turn(q, me) {
        return None;
    }
    triggers::nonland_card_milled(q, me, event)
}

/// "You may create that many 2/2 black Zombie Mutant creature tokens. Do this only once each turn." (CR 603.2h): a refusal
/// leaves it to be done later in the turn (the ruling).
fn may_create_that_many_once(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let many = item.data[0];
    if many == 0 || g.history().done_by(item) || !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&CREATE_ONCE))? {
        return Ok(());
    }
    g.note_done(item);
    tokens::create(g, item.controller, &ZOMBIE_MUTANT, many)?;
    Ok(())
}

fn each_player_gets_two_rad(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    rad::each_player_gets(g, 2);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ATTACKS, each_player_gets_two_rad, "Whenever this creature attacks, each player gets two rad counters."),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, nonland_milled_unless_done),
            may_create_that_many_once,
            "Whenever one or more nonland cards are milled, you may create that many 2/2 black Zombie Mutant creature tokens. Do this only once each turn.",
        )
        .sums_per_subject(),
    ],
    ..oracle::SCREECHING_SCORCHBEAST
};

pub static EXTRA: &[&CardDef] = &[&ZOMBIE_MUTANT];
