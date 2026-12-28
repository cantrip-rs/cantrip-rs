use cantrip_api::*;
use cantrip_mechanics::{choose, library, select, targets};
use cantrip_oracle as oracle;

/// "Target opponent mills three cards. Put a land card from their graveyard onto the battlefield tapped under your control. It gains
/// \"If this land would leave the battlefield, exile it instead of putting it anywhere else.\"" (CR 701.17a, 608.2d, 613.1f): the
/// card is chosen from that player's whole graveyard after the mill, not a target; nothing if the player is no longer a legal
/// target (CR 608.2b).
fn mill_and_take_a_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    let you = item.controller;
    g.mill(player, 3);
    g.end_sentence();
    let graveyard: Vec<ObjectId> = g.state().graveyard_cards(player).collect();
    let rule = select::land_cards(select::as_many_as_can(1));
    let chosen = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, graveyard, rule)?;
    if let Some(&card) = chosen.first() {
        let land = g.put_onto_battlefield(card, you, true)?;
        g.end_sentence();
        if g.is_on_battlefield(land) {
            let ability = EffectKind::AddAbility(AbilityRef::delayed(item.ability.card, 0));
            g.add_effect(item.object, land, ability, Duration::Indefinite);
        }
    }
    Ok(())
}

/// "Search your library for any number of Praetor cards, put them onto the battlefield, then shuffle." (CR 701.23b, 612.2)
fn search_for_praetors(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let rule = select::cards(select::ANY_NUMBER).with(select::subtype_card(Subtype::Praetor)).called("Praetor");
    library::find_to_battlefield(g, item.controller, item.object, rule, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        ability(
            cost("{2}, {T}"),
            mill_and_take_a_land,
            "{2}, {T}: Target opponent mills three cards. Put a land card from their graveyard onto the battlefield tapped under your control. It gains \"If this land would leave the battlefield, exile it instead of putting it anywhere else.\"",
        )
        .targets(&[targets::OPPONENT]),
        ability(
            cost("{10}, {T}").and(SACRIFICE_THIS),
            search_for_praetors,
            "{10}, {T}, Sacrifice Realmbreaker: Search your library for any number of Praetor cards, put them onto the battlefield, then shuffle.",
        ),
    ],
    delayed: &[AbilityDef::ExileOnLeave(ExileOnLeaveDef { text: "If this land would leave the battlefield, exile it instead of putting it anywhere else." })],
    ..oracle::REALMBREAKER_THE_INVASION_TREE
};
