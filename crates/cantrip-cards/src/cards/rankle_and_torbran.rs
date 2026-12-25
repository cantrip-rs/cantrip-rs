use cantrip_api::*;
use cantrip_mechanics::{effects, replacements, tokens, triggers::DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT};
use cantrip_oracle as oracle;

/// "Each player creates a Treasure token" (CR 111.1): one Treasure for each player, in turn order (CR 101.4).
fn each_player_creates_a_treasure(g: &mut dyn Game, _item: &StackItem) -> Result<(), Suspend> {
    tokens::each_player_creates(g, &tokens::TREASURE, 1)?;
    Ok(())
}

/// "If a source would deal damage to a player or battle this turn" (CR 614.1a, 120.3): damage of any source, combat or not, to
/// a player or a permanent that is a battle, of an amount above zero (CR 120.8).
fn damage_to_a_player_or_battle(q: &dyn Query, _: &Asker, _: ObjectId, proposal: &Proposal) -> bool {
    let Proposal::Damage(damage) = proposal else { return false };
    damage.amount > 0
        && match damage.target {
            Target::Player(_) => true,
            recipient => recipient.object().is_some_and(|id| q.chars(id).is(CardType::Battle)),
        }
}

/// "... it deals that much damage plus 2 instead" (CR 614.1a): the damage is 2 more, still dealt by the same source to the same
/// recipient.
fn plus_two(q: &dyn Query, asker: &Asker, _: ObjectId, proposal: &mut Proposal) {
    replacements::plus::<2>(q, asker, proposal);
}

/// "If a source would deal damage to a player or battle this turn, it deals that much damage plus 2 instead." The effect is about
/// the game, not any source, for the turn (CR 611.2a), so Rankle's controller gets a replacement effect until end of turn; each
/// resolution of it applies once (CR 614.5).
fn until_end_of_turn_damage_to_a_player_or_battle_is_two_more(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    g.add_player_effect(item.controller, item.object, EffectKind::ReplacementRule { card: item.ability.card, index: 0, value: 0, player: None }, Duration::EndOfTurn);
    Ok(())
}

/// "Whenever Rankle and Torbran deals combat damage to a player or battle, choose any number —" (CR 700.2, 603.3c): each chosen
/// mode is done once, in printed order; choosing none removes the trigger from the stack.
static CHOICE: ModalDef = modes(&[
    mode(each_player_creates_a_treasure, "Each player creates a Treasure token."),
    mode(effects::each_player_sacrifices_creatures::<1>, "Each player sacrifices a creature of their choice."),
    mode(until_end_of_turn_damage_to_a_player_or_battle_is_two_more, "If a source would deal damage to a player or battle this turn, it deals that much damage plus 2 instead."),
])
.choose(0, 3);

pub static CARD: CardDef = CardDef {
    abilities: &[modal_triggered(
        DEALS_COMBAT_DAMAGE_TO_PLAYER_OR_BATTLE_EVENT,
        &CHOICE,
        "Whenever it deals combat damage to a player or battle, choose any number \u{2014} \u{2022} Each player creates a Treasure token. \u{2022} Each player sacrifices a creature of their choice. \u{2022} If a source would deal damage to a player or battle this turn, it deals that much damage plus 2 instead.",
    )],
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, damage_to_a_player_or_battle, plus_two, "deals that much damage plus 2 instead")
        .text("If a source would deal damage to a player or battle this turn, it deals that much damage plus 2 instead.")],
    ..oracle::RANKLE_AND_TORBRAN
};
