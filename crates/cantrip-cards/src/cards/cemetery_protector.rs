use cantrip_api::*;
use cantrip_mechanics::graveyards::{self, shares_a_type_with_the_exiled_card};
use cantrip_mechanics::{tokens, triggers};
use cantrip_oracle as oracle;

/// "Whenever you play a land or cast a spell, if it shares a card type with the exiled card" (CR 305.1, 601.2i, 603.4): the land
/// played or the spell cast is the subject.
fn you_play_or_cast_one_of_its_types(q: &dyn Query, asker: &Asker, event: &Event) -> Option<Fired> {
    let (Event::LandPlayed { land: object, player, .. } | Event::SpellCast { spell: object, player, .. }) = *event else { return None };
    (player == asker.controller && shares_a_type_with_the_exiled_card(q, asker, object)).then_some(Fired { subject: Target::Object(object), data: [0, 0] })
}

/// "Create a 1/1 white Human creature token", the "if" checked again as the ability resolves (CR 603.4).
fn create_a_human(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let asker = g.item_asker(item, item.controller);
    if item.subject.object().is_some_and(|played| shares_a_type_with_the_exiled_card(g, &asker, played)) {
        tokens::create_humans::<1>(g, item)?;
    }
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(
            triggers::THIS_ENTERS,
            graveyards::exile_a_card_from_a_graveyard_with_this,
            "When this creature enters, exile a card from a graveyard.",
        ),
        triggered(
            when_asked(EventMask(EventMask::LAND_PLAYED.0 | EventMask::SPELL_CAST.0), you_play_or_cast_one_of_its_types),
            create_a_human,
            "Whenever you play a land or cast a spell, if it shares a card type with the exiled card, create a 1/1 white Human creature token.",
        ),
    ],
    ..oracle::CEMETERY_PROTECTOR
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN];
