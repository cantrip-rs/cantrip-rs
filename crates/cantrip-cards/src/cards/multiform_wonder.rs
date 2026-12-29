use cantrip_api::*;
use cantrip_mechanics::{choose, effects, pump, triggers};
use cantrip_oracle as oracle;

/// "This creature gains your choice of flying, vigilance, or lifelink until end of turn." (CR 608.2d): chosen as this resolves.
fn gains_a_keyword(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::gain_your_choice_until_end_of_turn(g, item, &CARD, item.object, &[Keyword::Flying, Keyword::Vigilance, Keyword::Lifelink])
}

/// "This creature gets +2/-2 or -2/+2 until end of turn." (CR 608.2d): which is chosen as this resolves.
fn shifts_its_size(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let chosen = choose::option(g, item.controller, item.object, item.ability.card, 3..5)?;
    let (power, toughness) = if chosen == 3 { (2, -2) } else { (-2, 2) };
    pump(g, item.object, item.object, power, toughness);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, effects::you_get_energy::<3>, "When this creature enters, you get {E}{E}{E} (three energy counters)."),
        ability(Cost::pay_energy(1), gains_a_keyword, "Pay {E}: This creature gains your choice of flying, vigilance, or lifelink until end of turn."),
        ability(Cost::pay_energy(1), shifts_its_size, "Pay {E}: This creature gets +2/-2 or -2/+2 until end of turn."),
    ],
    labels: &["Flying", "Vigilance", "Lifelink", "+2/-2", "-2/+2"],
    ..oracle::MULTIFORM_WONDER
};
