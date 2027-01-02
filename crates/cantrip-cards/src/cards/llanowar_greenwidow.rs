use cantrip_api::*;
use cantrip_mechanics::domain;
use cantrip_oracle as oracle;

/// "Return this card from your graveyard to the battlefield tapped. It gains 'If this permanent would leave the battlefield, exile it
/// instead of putting it anywhere else.'" (CR 400.7, 613.1f, 614.1a): the replacement is an ability of the permanent, which it has
/// for as long as nothing takes its abilities away. Nothing if the card has left the graveyard by then.
fn return_this_with_exile_on_leave(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let returned = g.put_onto_battlefield(item.object, item.controller, true)?;
    if g.is_on_battlefield(returned) {
        let ability = EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0));
        g.add_effect(item.object, returned, ability, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[ability(
        cost("{7}{G}"),
        return_this_with_exile_on_leave,
        "Domain \u{2014} {7}{G}: Return this card from your graveyard to the battlefield tapped. It gains \"If this permanent would leave the battlefield, exile it instead of putting it anywhere else.\" This ability costs {1} less to activate for each basic land type among lands you control.",
    )
    .from(ZoneKind::Graveyard)
    .cost_change(domain::ability_costs_less_per_basic_land_type)],
    delayed: &[AbilityDef::ExileOnLeave(ExileOnLeaveDef { text: "If this permanent would leave the battlefield, exile it instead of putting it anywhere else." })],
    ..oracle::LLANOWAR_GREENWIDOW
};
