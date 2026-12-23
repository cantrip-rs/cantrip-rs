use cantrip_api::*;
use cantrip_mechanics::triggers::{self, subject_gets};
use cantrip_oracle as oracle;

/// "A creature you control with base power and toughness 2/2" (CR 208.4b): what counters and pumps have made of it since does
/// not matter, only its printed or defined power and toughness and the effects that set them (the rulings).
fn your_two_two(q: &dyn Query, you: PlayerId, id: ObjectId) -> bool {
    q.controller(id) == you && q.chars(id).is(CardType::Creature) && q.chars(id).has_base_power_and_toughness(2, 2)
}

/// "Draw a card for each creature you control with base power and toughness 2/2" (CR 121.2, 608.2h): counted as the ability
/// resolves.
fn draw_for_each_two_two(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let count = g.permanents_of(you).into_iter().filter(|&id| your_two_two(&*g, you, id)).count() as u32;
    g.draw(you, count);
    Ok(())
}

/// "Whenever a creature you control with base power and toughness 2/2 attacks" (CR 508.3a, 603.2c): each such creature, separately,
/// as it is declared an attacker; the ability is about that attacker.
fn your_two_two_attacks(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if your_two_two(q, asker.controller, *attacker) => Fired::about(Target::Object(*attacker)),
        _ => None,
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            draw_for_each_two_two,
            "When Duskana enters, draw a card for each creature you control with base power and toughness 2/2.",
        ),
        triggered(
            when_asked(EventMask::ATTACKS, your_two_two_attacks),
            subject_gets::<3, 3>,
            "Whenever a creature you control with base power and toughness 2/2 attacks, it gets +3/+3 until end of turn.",
        ),
    ],
    ..oracle::DUSKANA_THE_RAGE_MOTHER
};
