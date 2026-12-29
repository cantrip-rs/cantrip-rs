use cantrip_api::*;
use cantrip_mechanics::{attach, copy, delayed, statics, targets};
use cantrip_oracle as oracle;

/// "Create a token that's a copy of this creature, except it has haste. Exile that token at the beginning of the next end step." (CR
/// 707.2, 707.9a, 603.7): the creature that has the ability, as it last was if it has left the battlefield (CR 608.2h). The haste is part
/// of the token's copiable values, and the exile is of every token made this way.
fn copy_with_haste(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let values = g.copiable_values(item.object).with_keyword(Keyword::Haste);
    copy::create_token_copy_exiled_at_next_end_step(g, item, values, 1)
}

pub static CARD: CardDef = CardDef {
    enchant: Some(targets::CREATURE),
    statics: &[static_ability(
        Layer::Ability,
        attach::attached_object,
        statics::grant_delayed_ability,
        "Enchanted creature has \"{T}: Create a token that's a copy of this creature, except it has haste. Exile that token at the beginning of the next end step.\"",
    )],
    delayed: &[
        ability(TAP, copy_with_haste, "{T}: Create a token that's a copy of this creature, except it has haste. Exile that token at the beginning of the next end step."),
        delayed_trigger(delayed::exile_subject, "Exile that token at the beginning of the next end step."),
    ],
    ..oracle::SPLINTER_TWIN
};
