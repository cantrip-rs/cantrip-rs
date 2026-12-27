use cantrip_api::*;
use cantrip_mechanics::{delayed, soulbond, statics, triggers};
use cantrip_oracle as oracle;

fn create_a_hasty_copy_without_soulbond(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let values = g.copiable_values(item.object).with_keyword(Keyword::Haste).without_soulbond();
    let tokens = g.create_token_copies_of(values, item.controller, 1)?;
    delayed::at_end_of_combat_about(g, item, 1, &tokens);
    Ok(())
}

/// Soulbond (CR 702.95). The ability is each paired creature's own (CR 113.6, 613.1f), so it copies that creature under that creature's
/// controller. "Except it has haste and loses soulbond" are exceptions, so copies of the token have haste and no soulbond too (CR 707.9a);
/// the token of the Phalanx keeps the rest of its text, but only another creature's soulbond can pair it.
pub static CARD: CardDef = CardDef {
    abilities: &soulbond::SOULBOND,
    delayed: &[
        triggered(
            triggers::BEGINNING_OF_YOUR_COMBAT,
            create_a_hasty_copy_without_soulbond,
            "At the beginning of combat on your turn, create a token that's a copy of this creature, except it has haste and loses soulbond. Exile it at end of combat.",
        ),
        delayed_trigger(delayed::exile_subject, "Exile it at end of combat."),
    ],
    statics: &[static_ability(
        Layer::Ability,
        soulbond::each_of_the_pair,
        statics::grant_delayed_ability,
        "As long as Mirage Phalanx is paired with another creature, each of those creatures has \"At the beginning of combat on your turn, create a token that's a copy of this creature, except it has haste and loses soulbond. Exile it at end of combat.\"",
    )],
    ..oracle::MIRAGE_PHALANX
};
