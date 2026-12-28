use cantrip_api::*;
use cantrip_mechanics::{statics, tokens, triggers};
use cantrip_oracle as oracle;

/// "Each Fungus and Saproling you control" (CR 205.3m, 613.1f): a permanent under the source's controller's control that is a
/// Fungus or a Saproling (or both, once) as the earlier layers made it, the words read through the source's text (CR 612.2).
fn your_fungi_and_saprolings(q: &dyn LayerQuery, source: ObjectId, affected: ObjectId, so_far: &Chars) -> bool {
    let words = q.words(source);
    (so_far.has_subtype(words.subtype(Subtype::Fungus)) || so_far.has_subtype(words.subtype(Subtype::Saproling)))
        && q.state().obj(affected).controller == q.state().obj(source).controller
}

/// Fungus Frolic: "Create two 1/1 green Saproling creature tokens." (CR 111.1): made together.
fn frolic(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create(g, item.controller, &tokens::SAPROLING, 2)?;
    Ok(())
}

pub static FUNGUS_FROLIC: CardDef = CardDef { spell: spell(&[], frolic), ..oracle::FUNGUS_FROLIC };

pub static CARD: CardDef = CardDef {
    delayed: &[mana_ability(TAP, add(Mana::G), "{T}: Add {G}.")],
    statics: &[static_ability(Layer::Ability, your_fungi_and_saprolings, statics::grant_delayed_ability, "Each Fungus and Saproling you control has \"{T}: Add {G}.\"")],
    abilities: &[triggered(triggers::YOUR_END_STEP, tokens::create_a_saproling, "At the beginning of your end step, create a 1/1 green Saproling creature token.")],
    adventure: Some(&FUNGUS_FROLIC),
    ..oracle::BRIGHTCAP_BADGER
};

pub static EXTRA: &[&CardDef] = &[&FUNGUS_FROLIC, &tokens::SAPROLING];
