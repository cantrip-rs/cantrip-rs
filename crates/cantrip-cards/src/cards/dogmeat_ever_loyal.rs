use cantrip_api::*;
use cantrip_mechanics::select::{self, Selection};
use cantrip_mechanics::{attach::is_enchanted_or_equipped, lands, library, tokens, triggers};
use cantrip_oracle as oracle;

/// "An Aura or Equipment card" (CR 205.3, 612.2).
const AURA_OR_EQUIPMENT: Selection = Selection::of(
    select::as_many_as_can(1),
    &[select::subtype_card_of_either::<{ lands::sub(Subtype::Aura) }, { lands::sub(Subtype::Equipment) }>()],
)
.called("Aura or Equipment");

/// "Mill five cards, then return an Aura or Equipment card from your graveyard to your hand." (CR 701.17a, 608.2d): no target; the
/// card is chosen from the whole graveyard after the mill.
fn mill_then_return(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    library::mill_then_return_a_card(g, item, 5, AURA_OR_EQUIPMENT)
}

/// "Whenever a creature you control that's enchanted or equipped attacks" (CR 508.3a, 301.5a, 303.4b): each such attacker
/// once, however many Auras and Equipment it has, whoever controls them.
fn an_enchanted_or_equipped_creature_you_control_attacks(q: &dyn Query, me: &Asker, event: &Event) -> Option<Fired> {
    let fired = triggers::creature_you_control_attacks(q, me, event)?;
    is_enchanted_or_equipped(q, fired.subject.object()?).then_some(fired)
}

fn create_a_junk_token(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    tokens::create_by_rule(g, item.controller, &tokens::JUNK, 1, false)?;
    Ok(())
}

pub static CARD: CardDef = CardDef {
    abilities: &[
        triggered(triggers::THIS_ENTERS, mill_then_return, "When Dogmeat enters, mill five cards, then return an Aura or Equipment card from your graveyard to your hand."),
        triggered(
            when_asked(EventMask::ATTACKS, an_enchanted_or_equipped_creature_you_control_attacks),
            create_a_junk_token,
            "Whenever a creature you control that's enchanted or equipped attacks, create a Junk token.",
        ),
    ],
    ..oracle::DOGMEAT_EVER_LOYAL
};

pub static EXTRA: &[&CardDef] = &[&tokens::JUNK];
