use cantrip_api::*;
use cantrip_mechanics::{effects, mana, statics, triggers};
use cantrip_oracle as oracle;

const STIR: Question = Question::new("Stir", "remove a slumber counter from Arixmethes?", "", "Remove one", "Leave them");

/// "You may remove a slumber counter from Arixmethes." (CR 608.2d): not asked with none left on it.
fn may_stir(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    if is_live(g, item.object)
        && g.obj(item.object).counters(CounterKind::Slumber) > 0
        && effects::ask_may(g, item.controller, item.object, Purpose::Ask(&STIR))?
    {
        g.remove_counters(item.object, CounterKind::Slumber, 1);
    }
    Ok(())
}

/// "It's a land. (It's not a creature.)" (CR 613.1d): its card types become land alone, and the core takes the creature types with them (CR
/// 205.1a).
fn a_land_and_nothing_else(_: &dyn LayerQuery, _: ObjectId, chars: &mut Chars) {
    chars.types = TypeSet::of(&[CardType::Land]);
}

pub static CARD: CardDef = CardDef {
    enters: Some(mana::enters_tapped_with_counters::<{ CounterKind::Slumber as usize }, 5>),
    statics: &[static_ability(
        Layer::Type,
        statics::itself_with_a_counter_of_kind::<{ CounterKind::Slumber as usize }>,
        a_land_and_nothing_else,
        "As long as Arixmethes has a slumber counter on it, it's a land. (It's not a creature.)",
    )],
    abilities: &[
        triggered(triggers::YOU_CAST_A_SPELL, may_stir, "Whenever you cast a spell, you may remove a slumber counter from Arixmethes."),
        mana_ability(TAP, add_each(&[Mana::G, Mana::U]), "{T}: Add {G}{U}."),
    ],
    ..oracle::ARIXMETHES_SLUMBERING_ISLE
};
