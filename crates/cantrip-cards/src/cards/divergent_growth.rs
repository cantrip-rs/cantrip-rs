use cantrip_api::*;
use cantrip_oracle as oracle;

/// "Until end of turn, lands you control gain '{T}: Add one mana of any color.'" The lands are the ones its controller has
/// as the spell resolves (CR 611.2c), each granted the card's delayed ability 0 (the mana ability below), and no land that
/// enters later (CR 613.1f). The granted ability is the land's own, so its {T} is subject to the land's tapped state.
fn lands_gain_any_color_mana(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let lands: Vec<ObjectId> = g
        .permanents_of(item.controller)
        .into_iter()
        .filter(|&id| g.chars(id).is(CardType::Land))
        .collect();
    instruction(g, |g| {
        for &land in &lands {
            g.add_effect(item.object, land, EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0)), Duration::EndOfTurn);
        }
    });
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], lands_gain_any_color_mana),
    // The granted ability (the card's delayed ability 0): the land it is on adds one mana of any color.
    delayed: &[mana_ability(TAP, add_any_color(1), "{T}: Add one mana of any color.")],
    ..oracle::DIVERGENT_GROWTH
};
