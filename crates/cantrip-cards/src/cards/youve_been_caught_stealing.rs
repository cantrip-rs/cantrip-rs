use cantrip_api::*;
use cantrip_mechanics::{history, lasting_rules, tokens};
use cantrip_oracle as oracle;

/// "You create a Treasure token for each opponent who was dealt damage this turn" (CR 120.3): an opponent counts once, whoever dealt it
/// and however often; loss of life is no damage.
fn bribe_the_guards(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let damaged = g.state().opponents(item.controller).filter(|&p| history::damage_dealt_to_player_this_turn(g.history(), p) > 0).count();
    tokens::create_by_rule(g, item.controller, &tokens::TREASURE, damaged as u32, false)?;
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(lasting_rules::lasting_rule_this_turn, "Threaten the Merchant \u{2014} Each creature blocks this turn if able."),
    mode(bribe_the_guards, "Bribe the Guards \u{2014} You create a Treasure token for each opponent who was dealt damage this turn."),
]);

pub static CARD: CardDef = CardDef {
    spell: Some(SpellDef::MODAL),
    modal: Some(&MODAL),
    lasting_rules: &[LastingRule { text: "Each creature blocks this turn if able.", rule: LastingRuleKind::MustBlock, applies: lasting_rules::every_creature }],
    ..oracle::YOUVE_BEEN_CAUGHT_STEALING
};

pub static EXTRA: &[&CardDef] = &[&tokens::TREASURE];
