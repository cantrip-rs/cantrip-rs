use cantrip_api::*;
use cantrip_mechanics::{creatures_you_control, effects, tokens, triggers};
use cantrip_oracle as oracle;

/// "When Linvala enters, if an opponent has more life than you, you gain 5 life" (CR 603.4, 119.3): the "if" is checked as the
/// ability would trigger and again as it resolves (`.condition`).
fn gain_five_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_life(g, item, 5)
}

/// "When Linvala enters, if an opponent controls more creatures than you, create a 3/3 white Angel creature token with flying"
/// (CR 111.1, 603.4): one token, under your control.
fn create_an_angel(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::ANGEL_3_3_FLYING, 1)?;
    Ok(())
}

/// Any one opponent with more is enough (CR 102.3).
fn an_opponent_has_more_life(q: &dyn Query, asker: &Asker) -> bool {
    let life = |player| q.state().player(player).life;
    q.state().opponents(asker.controller).any(|opponent| life(opponent) > life(asker.controller))
}

fn an_opponent_has_more_creatures(q: &dyn Query, asker: &Asker) -> bool {
    let mine = creatures_you_control(q, asker.controller);
    q.state().opponents(asker.controller).any(|opponent| creatures_you_control(q, opponent) > mine)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            gain_five_life,
            "When Linvala enters, if an opponent has more life than you, you gain 5 life.",
        )
        .condition(an_opponent_has_more_life),
        triggered(
            triggers::THIS_ENTERS,
            create_an_angel,
            "When Linvala enters, if an opponent controls more creatures than you, create a 3/3 white Angel creature token with flying.",
        )
        .condition(an_opponent_has_more_creatures),
    ],
    ..oracle::LINVALA_THE_PRESERVER
};

pub static EXTRA: &[&CardDef] = &[&tokens::ANGEL_3_3_FLYING];
