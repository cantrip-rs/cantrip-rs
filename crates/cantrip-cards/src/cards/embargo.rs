use cantrip_api::*;
use cantrip_mechanics::triggers::YOUR_UPKEEP;
use cantrip_oracle as oracle;

/// "You lose 2 life" (CR 119.3): losing life is not a cost, so it happens whatever the life total is.
fn lose_two_life(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.lose_life(item.controller, 2);
    Ok(())
}

/// "Nonland permanents don't untap during their controllers' untap steps" (CR 502.3): every nonland permanent, whoever
/// controls it, as the untap step begins. A rule of Embargo, not an ability of the permanents (CR 113.1a), so a permanent
/// that has lost its abilities is still under it (CR 613.1f). Lands are exempt and untap as usual.
fn nonland_permanents_dont_untap(q: &dyn Query, _: &Asker, id: ObjectId) -> bool {
    !q.chars(id).is(CardType::Land)
}

pub static CARD: CardDef = CardDef {
    abilities: &[triggered(YOUR_UPKEEP, lose_two_life, "At the beginning of your upkeep, you lose 2 life.")],
    untap_bans: &[nonland_permanents_dont_untap],
    ..oracle::EMBARGO
};
