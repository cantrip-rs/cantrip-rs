use cantrip_api::*;
use cantrip_mechanics::{lands::may_fetch_basic, tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever a creature you control with defender dies" (CR 700.4, 603.10a): a creature with defender as it last was on the
/// battlefield (a Wall token too), under the controller it last had. The card's own defender is not needed: the filter reads
/// the dead object's characteristics as they last were.
fn creature_with_defender_you_control_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, old| {
        let c = q.chars(old);
        c.is(CardType::Creature) && c.has(Keyword::Defender)
    })?;
    if q.controller(old) == me.controller { Fired::PLAIN } else { None }
}

/// "Create a 1/3 white Wall creature token with defender" (CR 111.1): the token `tokens::WALL_1_3_WHITE_DEFENDER`.
fn create_a_wall(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::WALL_1_3_WHITE_DEFENDER, 1)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS_OR_ATTACKS,
            create_a_wall,
            "Whenever this creature enters or attacks, create a 1/3 white Wall creature token with defender.",
        ),
        triggered(
            when_asked(EventMask::ZONE_CHANGE, creature_with_defender_you_control_dies),
            |g, item| may_fetch_basic(g, item.controller, item.object, true),
            "Whenever a creature you control with defender dies, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.",
        ),
    ],
    ..oracle::RAMPART_ARCHITECT
};

pub static EXTRA: &[&CardDef] = &[&tokens::WALL_1_3_WHITE_DEFENDER];
