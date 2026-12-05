use cantrip_api::*;
use cantrip_mechanics::{effects, mobilize};
use cantrip_oracle as oracle;

/// "Whenever a creature token you control leaves the battlefield" (CR 603.6c, 603.10a, 111.1): a token that was a creature as
/// it last was on the battlefield, under the controller it last had, leaving for any zone - one trigger for each, this
/// permanent leaving beside them still seeing them (the card's ruling). Whether it was attacking is carried as it last was
/// there (CR 506.4: combat forgets it the moment it leaves).
fn creature_token_you_control_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if from.is(ZoneKind::Battlefield)
                && q.obj(*old).token
                && q.chars(*old).is(CardType::Creature)
                && q.obj(*old).controller == me.controller =>
        {
            Some(Fired { subject: Target::None, data: [q.was_attacking(*old) as u32, 0] })
        }
        _ => None,
    }
}

/// "Draw a card if it was attacking. Otherwise, each opponent loses 1 life."
fn draw_if_it_was_attacking_otherwise_drain(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if item.data[0] == 1 {
        effects::draw(g, item, 1)
    } else {
        effects::each_opponent_loses_1_life(g, item)
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        mobilize::trigger::<1>("Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior creature token. Sacrifice it at the beginning of the next end step.)"),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_token_you_control_leaves),
            draw_if_it_was_attacking_otherwise_drain,
            "Whenever a creature token you control leaves the battlefield, draw a card if it was attacking. Otherwise, each opponent loses 1 life.",
        ),
    ],
    delayed: &[mobilize::SACRIFICE],
    ..oracle::ZURGO_STORMRENDER
};

pub static EXTRA: &[&CardDef] = &[&mobilize::WARRIOR];
