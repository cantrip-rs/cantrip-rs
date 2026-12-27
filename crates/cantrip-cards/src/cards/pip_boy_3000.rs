use cantrip_api::*;
use cantrip_mechanics::attach::{equip, put_counter_on_that_creature};
use cantrip_mechanics::{effects, targets, triggers};
use cantrip_oracle as oracle;

/// "Pick a Perk \u{2014} Put a +1/+1 counter on that creature." (CR 122.6): the creature that attacked, nothing if it has left.
fn pick_a_perk(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    put_counter_on_that_creature(g, item, CounterKind::PlusOne)
}

/// The mode is chosen as the trigger is put on the stack (CR 603.3c, 700.2), Check Map's targets with it (CR 603.3d).
static MODES: ModalDef = modes(&[
    mode(effects::loot, "Sort Inventory \u{2014} Draw a card, then discard a card."),
    mode(pick_a_perk, "Pick a Perk \u{2014} Put a +1/+1 counter on that creature."),
    mode(effects::untap_targets, "Check Map \u{2014} Untap up to two target lands.").targets(&[targets::LAND.between(0, 2)]),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        modal_triggered(
            triggers::ATTACHED_CREATURE_ATTACKS_SUBJECT,
            &MODES,
            "Whenever equipped creature attacks, choose one \u{2014} Sort Inventory; Pick a Perk; or Check Map.",
        ),
        equip(mana("{2}"), "Equip {2}"),
    ],
    ..oracle::PIP_BOY_3000
};
