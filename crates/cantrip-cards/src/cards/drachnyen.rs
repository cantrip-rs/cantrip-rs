use cantrip_api::*;
use cantrip_mechanics::attach::{attached_object, equip};
use cantrip_mechanics::{effects, statics, targets, triggers};
use cantrip_oracle as oracle;

const DAEMON_SWORD: &str = "Daemon Sword \u{2014} Equipped creature has menace and gets +X/+0, where X is the exiled card's power.";

/// "+X/+0, where X is the exiled card's power" (CR 607.2a): the total of every card exiled with it (the ruling), each power as the
/// card has it in exile; a card with none adds nothing. A total below zero is zero (CR 107.1b).
fn plus_the_exiled_cards_power(view: &dyn LayerQuery, source: ObjectId, chars: &mut Chars) {
    let x: i32 = view.exiled_with(view.linked_to(source)).into_iter().map(|card| view.chars(card).power.unwrap_or(0)).sum();
    if let Some(power) = &mut chars.power {
        *power += x.max(0);
    }
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            effects::exile_first_target_with_this,
            "Echo of the First Murder \u{2014} When Drach'Nyen enters, exile up to one target creature.",
        )
        .targets(&[targets::CREATURE.optional()]),
        equip(mana("{2}"), "Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)"),
    ],
    statics: &[
        static_ability(Layer::Ability, attached_object, statics::have_menace, DAEMON_SWORD),
        static_ability(Layer::PtModify, attached_object, plus_the_exiled_cards_power, DAEMON_SWORD).continues(),
    ],
    ..oracle::DRACHNYEN
};
