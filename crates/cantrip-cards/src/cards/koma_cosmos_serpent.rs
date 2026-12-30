use cantrip_api::*;
use cantrip_mechanics::{effects, targets, tokens, triggers};
use cantrip_oracle as oracle;

/// "Sacrifice another Serpent" (CR 701.21a, 109.2): any other permanent with that subtype.
fn another_serpent(q: &dyn Query, asker: &Asker, id: ObjectId) -> bool {
    id != asker.source && q.chars(id).has_subtype(q.words(asker.source).subtype(Subtype::Serpent))
}

/// "Create a 3/3 blue Serpent creature token named Koma's Coil."
fn a_coil(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::KOMAS_COIL, 1)?;
    Ok(())
}

/// "Tap target permanent. Its activated abilities can't be activated this turn" (CR 602.5, 605.1a): a permanent already
/// tapped is stopped all the same (the ruling), mana abilities included.
fn tap_and_stop_its_activations(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let Some(permanent) = targets::object(g, item, 0) else { return Ok(()) };
    g.tap(permanent);
    g.add_effect(item.object, permanent, EffectKind::CantActivateAbilities, Duration::EndOfTurn);
    Ok(())
}

static MODAL: ModalDef = modes(&[
    mode(tap_and_stop_its_activations, "Tap target permanent. Its activated abilities can't be activated this turn.")
        .targets(&[targets::PERMANENT]),
    mode(effects::this_gains_indestructible, "Koma gains indestructible until end of turn."),
]);

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::EACH_UPKEEP, a_coil, "At the beginning of each upkeep, create a 3/3 blue Serpent creature token named Koma's Coil."),
        modal_ability(
            sacrifice(1, another_serpent),
            &MODAL,
            "Sacrifice another Serpent: Choose one \u{2014}\n\u{2022} Tap target permanent. Its activated abilities can't be activated this turn.\n\u{2022} Koma gains indestructible until end of turn.",
        ),
    ],
    ..oracle::KOMA_COSMOS_SERPENT
};

pub static EXTRA: &[&CardDef] = &[&tokens::KOMAS_COIL];
