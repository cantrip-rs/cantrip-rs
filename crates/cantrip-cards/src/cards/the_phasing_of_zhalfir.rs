use cantrip_api::*;
use cantrip_mechanics::{effects, targets};
use cantrip_oracle as oracle;

/// The 2/2 black Phyrexian creature token (CR 111.4).
pub static PHYREXIAN: CardDef = CardDef {
    types: TypeSet::of(&[CardType::Creature]),
    colors: Some(ColorSet::of(Color::Black)),
    power: Some(2),
    toughness: Some(2),
    ..token!(Phyrexian)
};

/// "Another target nonland permanent" (CR 115.1, 109.1): whoever controls it, and not this Saga.
const ANOTHER_NONLAND_PERMANENT: TargetSpec = target(targets::other_nonland_permanent_filter);

/// I, II: "Another target nonland permanent phases out. It can't phase in for as long as you control this Saga." (CR 702.26b,
/// 611.2b): the rule begins just before the permanent phases out, since no effect can begin on one already phased out
/// (CR 702.26e). It never begins if the Saga is no longer its controller's by then, and the permanent phases out all the same. Once
/// it ends, the permanent phases in during its controller's next untap step, not at once (ruling 2022-09-09).
fn phases_out_while_you_control_this(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    instruction(g, |g| {
        g.add_effect(item.object, permanent, EffectKind::CantPhaseIn, Duration::WhileSourceControlled);
        g.phase_out(&[permanent]);
    });
    Ok(())
}

/// III: "Destroy all creatures. For each creature destroyed this way, its controller creates a 2/2 black Phyrexian creature token."
/// (CR 701.8a, 608.2h): one token for each creature that was destroyed, none for one that was indestructible or regenerated, to
/// whoever controlled it as it left. All the tokens are created together.
fn destroy_all_creatures_and_replace_with_phyrexians(g: &mut dyn Game, _: &StackItem) -> Result<(), Suspend> {
    let creatures = effects::creatures_on_the_battlefield(g);
    let destroyed = g.destroy_all(&creatures);
    g.end_sentence();
    let token = g.card_id(&PHYREXIAN);
    let tokens: Vec<(CardId, PlayerId)> = destroyed.permanents().iter().map(|&creature| (token, g.controller(creature))).collect();
    g.create_tokens_together(&tokens)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, phases_out_while_you_control_this, "I, II \u{2014} Another target nonland permanent phases out. It can't phase in for as long as you control this Saga.")
            .targets(&[ANOTHER_NONLAND_PERMANENT]),
        chapter(2, phases_out_while_you_control_this, "I, II \u{2014} Another target nonland permanent phases out. It can't phase in for as long as you control this Saga.")
            .targets(&[ANOTHER_NONLAND_PERMANENT]),
        chapter(3, destroy_all_creatures_and_replace_with_phyrexians, "III \u{2014} Destroy all creatures. For each creature destroyed this way, its controller creates a 2/2 black Phyrexian creature token."),
    ],
    ..oracle::THE_PHASING_OF_ZHALFIR
};

pub static EXTRA: &[&CardDef] = &[&PHYREXIAN];
