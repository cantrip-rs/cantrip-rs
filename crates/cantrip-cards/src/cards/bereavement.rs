use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever a green creature dies" (CR 700.4, 603.10a): a creature that was green as it last was on the battlefield, green a word of
/// this text (CR 612.2). The trigger is about its controller then (CR 608.2h), the player who discards.
fn a_green_creature_dies(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let green = q.words(me.source).color(Color::Green);
    let old = triggers::dying(q, me.source, triggers::Which::A, event, |q, id| q.chars(id).is(CardType::Creature) && q.chars(id).colors.has(green))?;
    Fired::about(Target::Player(q.controller(old)))
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, a_green_creature_dies),
        effects::that_player_discards_a_card,
        "Whenever a green creature dies, its controller discards a card.",
    )],
    ..oracle::BEREAVEMENT
};
