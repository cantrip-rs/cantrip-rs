use cantrip_api::*;
use cantrip_mechanics::{choose, effects, library, select, targets};
use cantrip_oracle as oracle;

const NAME: &str = "Linessa, Zephyr Mage";

/// "Target creature with mana value X" (CR 107.3a, 202.3, 115.1): X is announced before the target is chosen (CR 601.2b-c)
/// and judged again as the ability resolves (CR 608.2b). Before X is announced, every creature is allowed.
fn creature_with_mana_value_x(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::creature_filter(q, asker, t) && matches!(t, Target::Object(id) if targets::mana_value_is_x(q, id))
}

/// "Discard another card named Linessa, Zephyr Mage" (CR 701.9a): a card of the activator's hand with that name (CR 201.2a).
/// This permanent is on the battlefield, so any card of the hand is another.
fn card_named_linessa(q: &dyn Query, _: &Asker, card: ObjectId) -> bool {
    library::object_names(q, card).contains(&NAME)
}

/// "Returns a [kind] they control to its owner's hand" (CR 608.2d): the target player chooses one permanent of the kind they
/// control. Only those of the kind are offered, so with none of them nothing is asked and nothing returns.
fn return_one_of_kind_they_control(g: &mut dyn Game, player: PlayerId, source: ObjectId, kind: CardType) -> Result<(), Suspend> {
    let eligible: Vec<ObjectId> = g.permanents_of(player).into_iter().filter(|&id| g.chars(id).is(kind)).collect();
    let chosen = choose::select(g, player, source, Purpose::ReturnToHand, eligible, select::cards(select::exactly(1)))?;
    g.return_to_hand(&chosen);
    Ok(())
}

/// "Target player returns a creature they control to its owner's hand, then repeats this process for an artifact, an
/// enchantment, and a land" (CR 608.2d): one step per kind, in that order.
fn target_player_returns_a_creature_artifact_enchantment_and_land(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(player) = targets::player(g, item, 0) else { return Ok(()) };
    for kind in [CardType::Creature, CardType::Artifact, CardType::Enchantment, CardType::Land] {
        return_one_of_kind_they_control(g, player, item.object, kind)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        // The target is chosen after X is announced (CR 601.2b-c); the creature returns as the ability resolves (CR 608.2b).
        ability(
            cost("{X}{U}{U}").and(TAP),
            effects::return_each_target_to_hand,
            "{X}{U}{U}, {T}: Return target creature with mana value X to its owner's hand.",
        )
        .targets(&[target(creature_with_mana_value_x)])
        .targets_after_x(),
        ability(
            discard(1, card_named_linessa),
            target_player_returns_a_creature_artifact_enchantment_and_land,
            "Grandeur \u{2014} Discard another card named Linessa, Zephyr Mage: Target player returns a creature they control to its owner's hand, then repeats this process for an artifact, an enchantment, and a land.",
        )
        .targets(&[targets::PLAYER]),
    ],
    ..oracle::LINESSA_ZEPHYR_MAGE
};
