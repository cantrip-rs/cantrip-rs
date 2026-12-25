use cantrip_api::*;
use cantrip_mechanics::{double, modified, triggers::ward_discard};
use cantrip_oracle as oracle;

/// "Whenever a modified creature you control attacks" (CR 508.1m, 700.9): a creature you control that is modified (a counter, an
/// Equipment attached to it, or an Aura attached to it that its controller controls) is declared as an attacker; the ability is
/// about it.
fn modified_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    match event {
        Event::Attacks { attacker, .. } if q.controller(*attacker) == me.controller && modified::is_modified(q, *attacker) => {
            Fired::about(Target::Object(*attacker))
        }
        _ => None,
    }
}

const MODIFIED_CREATURE_YOU_CONTROL_ATTACKS: Trigger = when_asked(EventMask::ATTACKS, modified_creature_you_control_attacks);

/// "Double the number of each kind of counter on it. Then for each nontoken permanent attached to it, create a token that's a copy
/// of that permanent attached to that creature" (CR 701.10e, 707.2, 303.4, 301.5): the counters of every kind are doubled first,
/// then every nontoken permanent attached to the creature, whoever controls it, is copied under this ability's controller. The tokens
/// enter together, already attached: a copy of an Aura that can't enchant the creature is not created (CR 303.4i), and one of an
/// Equipment that can't equip it enters unattached (CR 301.5e).
fn double_and_copy_attachments(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Target::Object(creature) = item.subject else { return Ok(()) };
    let you = item.controller;
    double::each_kind_of_counter(g, &[creature]);
    let attachments: Vec<ObjectId> = g.state().battlefield().iter().copied().filter(|&a| g.attached_to(a) == Some(creature) && !g.obj(a).token).collect();
    let copies: Vec<(Copiable, PlayerId, ObjectId)> = attachments.iter().map(|&a| (g.copiable_values(a), you, creature)).collect();
    g.create_token_copies_attached(&copies)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ward_discard("Ward\u{2014}Discard a card."),
        triggered(
            MODIFIED_CREATURE_YOU_CONTROL_ATTACKS,
            double_and_copy_attachments,
            "Whenever a modified creature you control attacks, double the number of each kind of counter on it. Then for each nontoken permanent attached to it, create a token that's a copy of that permanent attached to that creature.",
        ),
    ],
    ..oracle::ARNA_KENNER_D_SKYCAPTAIN
};
