use cantrip_api::select::part;
use cantrip_api::*;
use cantrip_mechanics::library::find_to_top;
use cantrip_mechanics::select::{self, Part, Selection};
use cantrip_mechanics::statics;
use cantrip_oracle as oracle;

/// "Other enchantments you control" (CR 613.1f, layer 6): an enchantment as the earlier layers made it, under the source's
/// controller's control (by control, not ownership), other than the source itself.
fn other_enchantments_you_control(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let s = q.state();
    affected != source && so_far.is(CardType::Enchantment) && s.obj(affected).controller == s.obj(source).controller
}

fn enchantment(q: &dyn Query, choice: &Choice, _: u32) -> Verdict {
    Verdict::each(choice, |card| q.chars(card).is(CardType::Enchantment))
}

const ENCHANTMENT: Part = part(&(enchantment as SelectFn), 0, "");

/// "An enchantment card", which may be left unfound (CR 701.23b).
const ENCHANTMENT_CARD: Selection = Selection::of(select::up_to(1), &[ENCHANTMENT]).called("enchantment");

/// "Search your library for an enchantment card, reveal it, then shuffle and put that card on top." (CR 701.23, 701.20,
/// 701.24)
fn effect(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    find_to_top(g, item.controller, item.object, ENCHANTMENT_CARD, true)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    statics: &[static_ability(
        Layer::Ability,
        other_enchantments_you_control,
        statics::have_shroud,
        "Other enchantments you control have shroud. (They can't be the targets of spells or abilities.)",
    )],
    abilities: &[ability(
        cost("{1}").and(SACRIFICE_THIS),
        effect,
        "{1}, Sacrifice this enchantment: Search your library for an enchantment card, reveal it, then shuffle and put that card on top.",
    )],
    ..oracle::STERLING_GROVE
};
