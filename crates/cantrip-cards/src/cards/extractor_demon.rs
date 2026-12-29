use cantrip_api::*;
use cantrip_mechanics::{effects, library, targets, unearth};
use cantrip_oracle as oracle;

const ASK: Question = Question::new("MayMillTwo", "have target player mill two cards?", "They mill two cards only if you say yes", "Yes", "No");

/// "Whenever another creature leaves the battlefield" (CR 603.10a): any creature other than this one, whoever controls it, as
/// it last was on the battlefield.
fn another_creature_leaves(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::ZoneChange { old, from, .. }
            if *old != me.source && from.is(ZoneKind::Battlefield) && q.chars(*old).is(CardType::Creature) =>
        {
            Fired::PLAIN
        }
        _ => None,
    }
}

/// "You may have target player mill two cards" (CR 701.17a): asked of the ability's controller as it resolves; the target player
/// mills two only on a yes.
fn may_target_player_mills_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if !effects::ask_may(g, item.controller, item.object, Purpose::Ask(&ASK))? {
        return Ok(());
    }
    library::each_target_player_mills(g, item, 2)
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            when_asked(EventMask::ZONE_CHANGE, another_creature_leaves),
            may_target_player_mills_two,
            "Whenever another creature leaves the battlefield, you may have target player mill two cards.",
        )
        .targets(&[targets::PLAYER]),
        unearth::ability(mana("{2}{B}"), "Unearth {2}{B}"),
    ],
    delayed: &[unearth::EXILE],
    ..oracle::EXTRACTOR_DEMON
};
