use cantrip_api::*;
use cantrip_mechanics::{attach, choose, lands, select, tokens};
use cantrip_oracle as oracle;

/// "Create a 1/1 white Human Soldier creature token and a Food token" (CR 111.1, 111.10b): both at once.
fn create_a_human_soldier_and_a_food(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let both = [(g.card_id(&tokens::HUMAN_SOLDIER), you), (g.card_id(&tokens::FOOD), you)];
    g.create_tokens_worded(&both, false, None, g.words(item.object))?;
    Ok(())
}

const AURA: u16 = lands::sub(Subtype::Aura);
const EQUIPMENT: u16 = lands::sub(Subtype::Equipment);
const AURA_OR_EQUIPMENT: &[select::Part] = &[select::subtype_card_of_either::<AURA, EQUIPMENT>()];

/// "You may put an Aura or Equipment card from your hand or graveyard onto the battlefield. If an Equipment is put onto the battlefield
/// this way, you may attach it to a creature you control." (CR 303.4f, 608.2c, 608.2d): an Aura that could enchant nothing can't be chosen
/// (the ruling), and the one put there chooses what it enchants as it enters, not targeting.
fn may_put_an_aura_or_equipment(g: &mut dyn Game, item: &StackItem) -> Result<(), Suspend> {
    let you = item.controller;
    let mut shown = g.state().zone(Zone::hand(you)).to_vec();
    shown.extend(g.state().graveyard_cards(you));
    let aura = g.words(item.object).subtype(Subtype::Aura);
    shown.retain(|&card| !g.chars(card).has_subtype(aura) || g.could_enter(card, you));
    let rule = Selection::of(select::up_to(1), AURA_OR_EQUIPMENT).called("Aura or Equipment");
    if let Some(&card) = choose::select(g, you, item.object, Purpose::PutOntoBattlefield, shown, rule)?.first() {
        let entered = g.put_onto_battlefield(card, you, false)?;
        g.end_sentence();
        attach::may_attach_entered_equipment_to_a_creature(g, you, item.object, entered)?;
    }
    Ok(())
}

const PUT_ONE: &str = "II, III \u{2014} You may put an Aura or Equipment card from your hand or graveyard onto the battlefield. If an Equipment is put onto the battlefield this way, you may attach it to a creature you control.";

pub static CARD: CardDef = CardDef {
    abilities: &[
        chapter(1, create_a_human_soldier_and_a_food, "I \u{2014} Create a 1/1 white Human Soldier creature token and a Food token. (A Food token is an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        chapter(2, may_put_an_aura_or_equipment, PUT_ONE),
        chapter(3, may_put_an_aura_or_equipment, PUT_ONE),
    ],
    ..oracle::VAULT_101_BIRTHDAY_PARTY
};

pub static EXTRA: &[&CardDef] = &[&tokens::HUMAN_SOLDIER, &tokens::FOOD];
