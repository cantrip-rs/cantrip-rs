use cantrip_api::*;
use cantrip_mechanics::{effects, history, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you create one or more tokens for the first time each turn" (CR 111.2, 603.2c, 603.2d): a token you created, and no
/// token of yours created earlier this turn - the history ends just before the events of this time, so the tokens of one batch all
/// see none before them. `for_the_first_time` makes the batch one trigger.
fn you_create_a_token_for_the_first_time_each_turn(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    if triggers::created_by(q, me.controller, event).is_some() && !history::created_a_token_this_turn(q, me.controller) {
        Fired::PLAIN
    } else {
        None
    }
}

const YOU_CREATE_A_TOKEN_FOR_THE_FIRST_TIME_EACH_TURN: Trigger =
    when_asked(EventMask::ZONE_CHANGE, you_create_a_token_for_the_first_time_each_turn).for_the_first_time();

/// "Creature tokens you control gain double strike until end of turn" (CR 702.4, 611.2c): the creature tokens you control as it
/// resolves, none that come later.
fn creature_tokens_you_control_gain_double_strike(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::creatures_you_control_where_gain(g, item, &[Keyword::DoubleStrike], |q, id| q.obj(id).token);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            YOU_CREATE_A_TOKEN_FOR_THE_FIRST_TIME_EACH_TURN,
            tokens::create_birds::<1>,
            "Whenever you create one or more tokens for the first time each turn, create a 1/1 white Bird creature token with flying.",
        ),
        ability(
            cost("{3}{U}{R}{W}"),
            creature_tokens_you_control_gain_double_strike,
            "{3}{U}{R}{W}: Creature tokens you control gain double strike until end of turn.",
        ),
    ],
    ..oracle::AKIM_THE_SOARING_WIND
};

pub static EXTRA: &[&CardDef] = &[&tokens::BIRD];
