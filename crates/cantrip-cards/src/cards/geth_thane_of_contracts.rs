use cantrip_api::*;
use cantrip_mechanics::statics::{other_creatures_you_control, plus_pt};
use cantrip_mechanics::targets;
use cantrip_oracle as oracle;

/// "Return target creature card from your graveyard to the battlefield. It gains 'If this creature would leave the battlefield, exile
/// it instead of putting it anywhere else.'" (CR 400.7, 613.1f, 614.1a): the card put onto the battlefield under its
/// controller, which has that ability if it is on the battlefield, for as long as nothing takes its abilities away.
/// Nothing if it is no longer a legal target (CR 608.2b).
fn return_target_creature_card_with_exile_on_leave(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(card) = targets::object(g, item, 0) else { return Ok(()) };
    let returned = g.put_onto_battlefield(card, item.controller, false)?;
    if g.is_on_battlefield(returned) {
        let ability = EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0));
        g.add_effect(item.object, returned, ability, Duration::Indefinite);
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    // "Other creatures you control get -1/-1." (CR 613.1g, 613.4c)
    statics: &[static_ability(Layer::PtModify, other_creatures_you_control, plus_pt::<-1, -1>, "Other creatures you control get -1/-1.")],
    abilities: &[ability(
        cost("{1}{B}{B}").and(TAP),
        return_target_creature_card_with_exile_on_leave,
        "{1}{B}{B}, {T}: Return target creature card from your graveyard to the battlefield. It gains \"If this creature would leave the battlefield, exile it instead of putting it anywhere else.\" Activate only as a sorcery.",
    )
    .targets(&[targets::CREATURE_CARD_IN_YOUR_GRAVEYARD])
    .sorcery_speed()],
    delayed: &[AbilityDef::ExileOnLeave(ExileOnLeaveDef { text: "If this creature would leave the battlefield, exile it instead of putting it anywhere else." })],
    ..oracle::GETH_THANE_OF_CONTRACTS
};
