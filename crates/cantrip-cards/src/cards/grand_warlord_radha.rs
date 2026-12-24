use cantrip_api::*;
use cantrip_mechanics::triggers;
use cantrip_oracle as oracle;

/// "add that much mana in any combination of {R} and/or {G}. Until end of turn, you don't lose this mana as steps and phases end"
/// (CR 106.1b, 106.4, 500.5): as many units as the trigger counted, each one's colour chosen on its own, all lasting until the end of
/// the turn (the same procedure as Klauth, Unrivaled Ancient).
fn add_that_much_red_and_green_until_end_of_turn(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_mana_in_any_combination_with(&g.item_asker(item, item.controller), ColorSet(0b11000), item.data[0], None, ManaLasts::Turn)
}

/// Haste comes from the Oracle keywords (CR 702.10). The ability is not a mana ability (CR 605.1b): it uses the stack and can be
/// responded to before the mana is added. The trigger is `triggers::you_attack_counting_attackers`: creatures put onto the battlefield
/// attacking were never declared, so they are not counted (the 2018-04-27 ruling).
pub static CARD: CardDef = CardDef {
    abilities: &[triggered(
        when_asked(EventMask::ATTACKERS_DECLARED, triggers::you_attack_counting_attackers),
        add_that_much_red_and_green_until_end_of_turn,
        "Whenever one or more creatures you control attack, add that much mana in any combination of {R} and/or {G}. Until end of turn, you don't lose this mana as steps and phases end.",
    )
    .produces_mana()],
    ..oracle::GRAND_WARLORD_RADHA
};
