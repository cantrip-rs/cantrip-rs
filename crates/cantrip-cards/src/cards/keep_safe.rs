use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// "Target spell that targets a permanent you control" (CR 115.1a): one of its targets is enough (the ruling), and a permanent that has
/// left the battlefield is none, so this is asked again as Keep Safe resolves (CR 608.2b).
fn spell_that_targets_a_permanent_you_control(q: &dyn Query, asker: &Asker, t: Target) -> bool {
    targets::spell_with_a_target(q, t, |target| targets::permanent_you_control_filter(q, asker, target))
}

/// "Counter target spell that targets a permanent you control. Draw a card." (CR 701.6a, 121.1): the card is drawn also when the spell
/// can't be countered (the ruling); with its one target illegal Keep Safe doesn't resolve (CR 608.2b).
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    effects::counter_first_target(g, item)?;
    g.end_sentence();
    effects::draw_a_card(g, item)
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[target(spell_that_targets_a_permanent_you_control)], effect),
    ..oracle::KEEP_SAFE
};
