use cantrip_api::*;
use cantrip_mechanics::{attach::{self, attached_to_it, tap_enchanted}, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "When this Aura enters, tap enchanted permanent and investigate" (CR 303.4m, 701.26a, 701.16a): the enchanted permanent is
/// tapped as the ability resolves, and the Clue is made for the Aura's controller whatever then happens to the Aura (CR 608.2h).
fn tap_enchanted_and_investigate(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tap_enchanted(g, item)?;
    tokens::investigate(g, item.controller)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE_OR_PLANESWALKER),
    // "Enchanted permanent doesn't untap during its controller's untap step" (CR 502.3), as Paralyze's untap ban.
    untap_bans: &[attached_to_it],
    // "... and its activated abilities can't be activated" (CR 602.5).
    activation_rules: &[attach::enchanted_permanent_cant_activate],
    abilities: &[triggered(
        triggers::THIS_ENTERS,
        tap_enchanted_and_investigate,
        "When this Aura enters, tap enchanted permanent and investigate.",
    )],
    ..oracle::HOLD_FOR_QUESTIONING
};

pub static EXTRA: &[&CardDef] = &[&tokens::CLUE];
