use cantrip_api::*;
use cantrip_mechanics::{effects, tokens, triggers};
use cantrip_oracle as oracle;

/// The 1/1 green Plant creature token (CR 111.4). Grismold, the Dreadsower makes it; the Plant that Nissa, Voice of Zendikar and
/// Avenger of Zendikar make is 0/1, so it is not `tokens::PLANT`.
pub static PLANT_1_1: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Green)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(1),
    toughness: Some(1),
    ..token!(Plant)
};

/// "Each player creates a 1/1 green Plant creature token" (CR 101.4, 111.1): each player in turn order, starting with you, makes
/// one under their own control, all together as one event.
fn each_player_creates_a_plant(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    tokens::each_player_creates(g, &PLANT_1_1, 1)?;
    Ok(())
}

/// "Whenever a creature token dies" (CR 700.4, 603.10a, 111.7): a creature that was a token as it last was on the battlefield
/// (CR 400.7), its controller no matter. Each token that dies triggers it, the simultaneous deaths of several included.
fn a_creature_token_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, .. } if q.obj(*old).token => triggers::creature_dies(q, me.source, event),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::YOUR_END_STEP,
            each_player_creates_a_plant,
            "At the beginning of your end step, each player creates a 1/1 green Plant creature token.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, a_creature_token_dies),
            effects::plus_one_counter_on_this,
            "Whenever a creature token dies, put a +1/+1 counter on Grismold.",
        ),
    ],
    ..oracle::GRISMOLD_THE_DREADSOWER
};

pub static EXTRA: &[&CardDef] = &[&PLANT_1_1];
