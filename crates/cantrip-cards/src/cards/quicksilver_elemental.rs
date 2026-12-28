use cantrip_api::*;
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "This creature gains all activated abilities of target creature until end of turn" (CR 611.2c): those it has as this resolves, mana
/// abilities and activated keywords among them, whoever controls it; each names this creature where its text names its source (CR 201.5b,
/// the rulings), and one resolved a second time is another instance with its own limits (CR 113.2c).
fn gain_all_activated_abilities_of_target_creature(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(creature) = targets::object(g, item, 0) else { return Ok(()) };
    g.gains_activated_abilities_of(item.object, item.object, creature, None, Duration::EndOfTurn);
    Ok(())
}

/// "You may spend blue mana as though it were mana of any color to pay the activation costs of this creature's abilities" (CR 609.4b):
/// every ability it has, however it has it, and blue mana alone; {C} is no color. "Blue" is a word of its text (CR 612.2).
fn blue_as_any_color_for_its_abilities(q: &dyn Query, asker: &Asker, spending: &SpendingAsked, mana: Mana, other: Mana) -> bool {
    spending.player == asker.controller
        && spending.source == Some(asker.source)
        && matches!(spending.purpose, SpendingFor::Activating(..))
        && mana == q.words(asker.source).color(Color::Blue).mana()
        && other.color().is_some()
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(cost("{U}"), gain_all_activated_abilities_of_target_creature, "{U}: This creature gains all activated abilities of target creature until end of turn.")
        .targets(&[targets::CREATURE])],
    spend_as_though: &[blue_as_any_color_for_its_abilities],
    ..oracle::QUICKSILVER_ELEMENTAL
};
