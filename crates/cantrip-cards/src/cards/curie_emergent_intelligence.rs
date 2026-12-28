use cantrip_api::*;
use cantrip_mechanics::{effects, triggers};
use cantrip_oracle as oracle;

/// "Whenever Curie deals combat damage to a player, draw cards equal to its base power" (CR 120.3, 121.1, 208.1): the base power
/// is the printed power of Curie as it is now, or as it last was on the battlefield once it has left (CR 608.2h), so a pump
/// spell does not add cards (CR 208.4a). Power from a copy effect is part of the copiable values, so a copy draws by the power
/// of what it copies.
fn draw_cards_equal_to_base_power(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let cards = g.chars(item.object).base_power.unwrap_or(0).max(0) as u32;
    effects::draw(g, item, cards)
}

/// "Another nontoken artifact creature you control" (CR 109.5, 111.1): not Curie itself, not a token, an artifact and a creature
/// under the activator's control, as the cost is paid.
fn another_nontoken_artifact_creature_you_control(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source
        && q.controller(id) == asker.controller
        && !q.obj(id).token
        && q.chars(id).is(CardType::Artifact)
        && q.chars(id).is(CardType::Creature)
}

/// "Curie becomes a copy of the exiled creature, except it has 'Whenever this creature deals combat damage to a player, draw cards equal
/// to its base power'" (CR 707.2, 707.9a): the copiable values of the creature the exile, the first part of the cost, took, as it last was on
/// the battlefield (CR 608.2h): what it was a copy of, not the card in exile. The effect states no duration, so it lasts (CR 611.2a).
fn become_copy_of_exiled(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let exiled = g.history().ability_cost_objects(item.serial, CostPart(0)).next();
    let Some(creature) = exiled else { return Ok(()) };
    let trigger = AbilityRef { card: g.card_id(&CARD), index: 0 };
    let copied = g.copiable_values(creature);
    let values = copied.with_ability(trigger);
    g.become_copy(item.object, item.object, copied, values, Duration::Indefinite);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER,
            draw_cards_equal_to_base_power,
            "Whenever Curie deals combat damage to a player, draw cards equal to its base power.",
        ),
        ability(
            cost("{1}{U}").and(exile_permanents(1, another_nontoken_artifact_creature_you_control)),
            become_copy_of_exiled,
            "{1}{U}, Exile another nontoken artifact creature you control: Curie becomes a copy of the exiled creature, except it has \"Whenever this creature deals combat damage to a player, draw cards equal to its base power.\"",
        ),
    ],
    ..oracle::CURIE_EMERGENT_INTELLIGENCE
};
