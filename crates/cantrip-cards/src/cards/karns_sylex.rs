use cantrip_api::*;
use cantrip_mechanics::{effects::destroy_nonland_permanents_with_mana_value_at_most, mana};
use cantrip_oracle as oracle;

/// "Players can't pay life to cast spells or to activate abilities that aren't mana abilities." (CR 101.2, 118.3, 119.4):
/// every player, as the spell or ability is cast or activated. A mana ability may still take life, a payment of 0 life is
/// always possible (CR 119.4b), and what a resolving spell or ability has a player pay is untouched (the rulings).
fn no_life_for_spells_or_abilities(_: &dyn Query, _: &Asker, _: PlayerId, paid_for: CostFor, payment: CostPayment) -> bool {
    matches!(payment, CostPayment::Life) && paid_for != CostFor::ManaAbility
}

/// "Destroy each nonland permanent with mana value X or less." (CR 701.8a, 202.3, 107.3a): all at once, the Sylex already gone
/// to exile as part of the cost.
fn destroy_each(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    destroy_nonland_permanents_with_mana_value_at_most(g, item.x);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped),
    abilities: &[ability(
        cost("{X}").and(TAP).and(EXILE_THIS),
        destroy_each,
        "{X}, {T}, Exile Karn's Sylex: Destroy each nonland permanent with mana value X or less. Activate only as a sorcery.",
    )
    .sorcery_speed()],
    cost_bans: &[no_life_for_spells_or_abilities],
    ..oracle::KARNS_SYLEX
};
