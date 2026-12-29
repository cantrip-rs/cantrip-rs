use cantrip_api::*;
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Whenever another blue creature you control enters" (CR 603.6a, 105.2): another creature you control as it entered, and blue as
/// it is on the battlefield. "Blue" is a word of this creature's text (CR 612.2).
fn another_blue_creature_you_control_enters(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::another_creature_you_control_enters(q, me, event)?;
    let creature = fired.subject.object()?;
    q.chars(creature).colors.has(q.words(me.source).color(Color::Blue)).then_some(fired)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ZONE_CHANGE, another_blue_creature_you_control_enters),
        effects::target_player_mills::<2>,
        "Whenever another blue creature you control enters, target player mills two cards.",
    )
    .targets(&[targets::PLAYER])],
    ..oracle::SAGES_ROW_DENIZEN
};
