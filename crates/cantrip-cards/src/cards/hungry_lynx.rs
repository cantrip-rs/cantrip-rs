use cantrip_api::*;
use cantrip_mechanics::protection::from_subtype_apply;
use cantrip_mechanics::statics::your_of_subtype;
use cantrip_mechanics::triggers::{self, Which};
use cantrip_mechanics::{effects, lands, targets, tokens};
use cantrip_oracle as oracle;

/// The 1/1 black Rat creature token with deathtouch (CR 111.4).
pub static RAT_DEATHTOUCH: CardDef = CardDef { keywords: Keywords::of(&[Keyword::Deathtouch]), text: "Deathtouch", ..tokens::RAT };

/// "Target opponent creates a ... Rat" (CR 111.2): the opponent owns and controls it.
fn target_opponent_creates_a_rat(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    tokens::create(g, player, &RAT_DEATHTOUCH, 1)?;
    Ok(())
}

/// "Whenever a Rat dies" (CR 700.4, 603.10a): any permanent that was a Rat as it last was on the battlefield, anyone's.
fn a_rat_dies(q: &dyn Query, source: ObjectId, event: &Event) -> Option<Fired> {
    triggers::dying(q, source, Which::A, event, |q, id| q.chars(id).has_subtype(q.words(source).subtype(Subtype::Rat)))?;
    Fired::PLAIN
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        your_of_subtype::<{ lands::sub(Subtype::Cat) }>,
        from_subtype_apply::<{ lands::sub(Subtype::Rat) }>,
        "Cats you control have protection from Rats.",
    )],
    abilities: &[
        triggered(triggers::YOUR_END_STEP, target_opponent_creates_a_rat, "At the beginning of your end step, target opponent creates a 1/1 black Rat creature token with deathtouch.")
            .targets(&[targets::OPPONENT]),
        triggered(
            when(EventMask::ZONE_CHANGE, a_rat_dies),
            effects::plus_one_counter_on_each_of_subtype_you_control::<{ lands::sub(Subtype::Cat) }>,
            "Whenever a Rat dies, put a +1/+1 counter on each Cat you control.",
        ),
    ],
    ..oracle::HUNGRY_LYNX
};

pub static EXTRA: &[&CardDef] = &[&RAT_DEATHTOUCH];
