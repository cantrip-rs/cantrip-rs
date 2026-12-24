use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever Rat King or another nontoken creature you control leaves the battlefield" (CR 603.6c, 603.10a, 700.4, 700.7): a creature
/// you control leaving the battlefield to any zone, dying included, looked back on as it last was. This permanent whatever it is;
/// another creature only if it is not a token ("nontoken", CR 111.1).
fn creature_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield)
                && triggers::Which::ThisOrAnother.admits(me.source, *old, || !q.obj(*old).token && q.chars(*old).is(CardType::Creature))
                && q.controller(*old) == me.controller =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "Create a 1/1 black Rat creature token" (CR 111.1).
fn rat_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::RAT, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_you_control_leaves),
            rat_token,
            "Whenever Rat King or another nontoken creature you control leaves the battlefield, create a 1/1 black Rat creature token.",
        ),
        ability(
            cost("{2}").and(sacrifice(1, targets::token_you_control)),
            |g, item| effects::draw(g, item, 1),
            "{2}, Sacrifice a token: Draw a card.",
        ),
    ],
    ..oracle::RAT_KING_PALE_PIPER
};

pub static EXTRA: &[&CardDef] = &[&tokens::RAT];
