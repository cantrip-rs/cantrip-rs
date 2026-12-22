use cantrip_api::*;
use cantrip_mechanics::{prevention, replacements, select};
use cantrip_oracle as oracle;

fn you_control(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |id| q.controller(id) == choice.chooser)
}

/// "A source you control": any source of damage (`prevention::damage_sources`) the player choosing controls, or controlled as it
/// was last where it was (CR 609.7a, 608.2h). It is chosen before the coin is flipped and is no target.
const SOURCE_YOU_CONTROL: Selection = Selection::of(select::exactly(1), &[select::part(&(you_control as SelectFn), 0, "")]).called("source of damage");

fn choose_a_source_and_flip(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let source = prevention::choose_source(g, item, SOURCE_YOU_CONTROL)?;
    let won = g.flip_coin(item.controller);
    g.end_sentence();
    let Some(source) = source else { return Ok(()) };
    let card = item.ability.card;
    let kind = if won {
        EffectKind::Replacement { card, index: 0, to: Target::None, into: Target::None, value: 0 }
    } else {
        EffectKind::Prevention { card, index: 0, to: Target::None, shield: Shield::NextTime }
    };
    g.add_effect(item.object, source, kind, Duration::EndOfTurn);
    Ok(())
}

pub static CARD: CardDef = CardDef {
    spell: spell(&[], choose_a_source_and_flip),
    granted_replacements: &[granted_replacement(ReplacementKind::Damage, replacements::damage_from_chosen_source, replacements::it_deals_double_that_damage,
        "deals double that damage instead")
        .once()
        .text("If you win the flip, the next time that source would deal damage this turn, it deals double that damage instead.")],
    granted_preventions: &[prevention::FROM_CHOSEN_SOURCE
        .text("If you lose the flip, the next time it would deal damage this turn, prevent that damage.")],
    ..oracle::DESPERATE_GAMBIT
};
