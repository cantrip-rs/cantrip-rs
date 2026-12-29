use cantrip_api::*;
use cantrip_mechanics::{delayed, effects, tokens, triggers::LANDFALL};
use cantrip_oracle as oracle;

/// The 7/1 red Elemental creature token with trample and haste that Zektar makes (CR 111.1, 111.4). Only this card makes it, so
/// it stays here.
pub static ELEMENTAL_7_1_RED_TRAMPLE_HASTE: CardDef = CardDef {
    colors: Some(ColorSet::of(Color::Red)),
    types: TypeSet::of(&[CardType::Creature]),
    power: Some(7),
    toughness: Some(1),
    keywords: Keywords::of(&[Keyword::Trample, Keyword::Haste]),
    text: "Trample, haste",
    ..token!(Elemental)
};

/// "Create a 7/1 red Elemental creature token with trample and haste. Exile it at the beginning of the next end step." (CR
/// 111.1): the token is carried to its delayed exile by object identity (CR 603.7c, 400.7), so only the token made here is
/// exiled at the next end step.
fn create_a_7_1_elemental(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let created = tokens::create(g, item.controller, &ELEMENTAL_7_1_RED_TRAMPLE_HASTE, 1)?;
    delayed::at_next_end_step_about(g, item, 0, &created);
    Ok(())
}

pub static EXTRA: &[&CardDef] = &[&ELEMENTAL_7_1_RED_TRAMPLE_HASTE];

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            LANDFALL,
            effects::may_put_a_counter_on_this::<{ CounterKind::Quest as usize }>,
            "Landfall \u{2014} Whenever a land you control enters, you may put a quest counter on this enchantment.",
        ),
        ability(
            remove_counters(CounterKind::Quest, 3).and(SACRIFICE_THIS),
            create_a_7_1_elemental,
            "Remove three quest counters from this enchantment and sacrifice it: Create a 7/1 red Elemental creature token with trample and haste. Exile it at the beginning of the next end step.",
        ),
    ],
    delayed: &[delayed_trigger(delayed::exile_subject, "Exile it at the beginning of the next end step.")],
    ..oracle::ZEKTAR_SHRINE_EXPEDITION
};
