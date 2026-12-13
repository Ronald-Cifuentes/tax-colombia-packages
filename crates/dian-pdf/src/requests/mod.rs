use dian::catalog;
use dian::fields::{Flag, Identifier, Text};
use dian::header::{DocumentHeader, Moment};
use dian::health::HealthFields;
use dian::invoice::InvoiceRequest;
use dian::lines::InvoiceLine;
use dian::notes::{CreditNoteRequest, DebitNoteRequest};
use dian::parties::document_types::{
    EQUIVALENT_CREDIT_NOTE, EQUIVALENT_DEBIT_NOTE, POINT_OF_SALE, SUPPORT_DOCUMENT,
    SUPPORT_DOCUMENT_ADJUSTMENT,
};
use dian::parties::{Company, Customer};
use dian::references::BillingReference;
use dian::taxes::TaxTotal;
use dian::totals::LegalMonetaryTotals;
use dian::ubl::Amount;
use dian::unique_code::Stamped;
use serde::Deserialize;

use crate::printable_document::{
    AllowanceCharge, BankAccount, DocumentKind, DocumentReference, Establishment, Export,
    HealthSector, HealthUser, Issuer, Line, LineAllowanceCharge, LineTax, MonetaryTotals,
    OrderReference, Party, PaymentForm, PrintableDocument, Resolution, TaxSubtotal,
};
use crate::templates::Template;

mod event;
mod payroll;
mod point_of_sale;
#[cfg(test)]
mod tests;

pub use event::event;
pub use payroll::{PayrollContext, payroll, payroll_adjustment};

const CONTINGENCY_INVOICE: u32 = 3;
const CREDIT_NOTE: u32 = 4;
const DEBIT_NOTE: u32 = 5;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Seller {
    pub name: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct BankAccountRequest {
    pub description: Text,
    pub number: Text,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct LineAnnotations {
    pub lot_code: Option<Text>,
    pub date_of_due: Option<Text>,
    pub purchase_order_number: Option<Text>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct HealthUserAnnotations {
    pub identification_number: Option<Text>,
    pub first_name: Option<Text>,
    pub middle_name: Option<Text>,
    pub surname: Option<Text>,
    pub second_surname: Option<Text>,
    pub health_type_document_identification_id: Option<Identifier>,
    pub autorization_numbers: Option<Text>,
    pub mipres: Option<Text>,
    pub mipres_delivery: Option<Text>,
    pub co_payment: Option<Amount>,
    pub moderating_fee: Option<Amount>,
    pub shared_payment: Option<Amount>,
    pub advance_payment: Option<Amount>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct HealthAnnotations {
    #[serde(default)]
    pub print_users_info_to_pdf: Flag,
    #[serde(default)]
    pub users_info: Vec<HealthUserAnnotations>,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RepresentationRequest {
    pub head_note: Option<Text>,
    pub foot_note: Option<Text>,
    pub ivaresponsable: Option<Text>,
    pub nombretipodocid: Option<Text>,
    pub tarifaica: Option<Text>,
    pub seze: Option<Text>,
    pub number_account: Option<Text>,
    pub seller: Option<Seller>,
    #[serde(default)]
    pub bank_accounts: Vec<BankAccountRequest>,
    pub previous_balance: Option<Amount>,
    pub disable_confirmation_text: Option<Flag>,
    #[serde(default, alias = "credit_note_lines", alias = "debit_note_lines")]
    pub invoice_lines: Vec<LineAnnotations>,
    pub health_fields: Option<HealthAnnotations>,
}

#[derive(Debug, Clone, Copy)]
pub struct Context<'a> {
    pub company: &'a Company,
    pub resolution: &'a Resolution,
    pub stamped: &'a Stamped,
    pub today: Moment<'a>,
    pub template: Template,
    pub representation: &'a RepresentationRequest,
}

fn text(value: Option<&Text>) -> Option<String> {
    value.map(|text| text.0.clone())
}

fn numeric(value: Option<&Text>) -> Option<Amount> {
    value.and_then(|text| text.as_str().parse().ok())
}

fn liability_names(primary: Option<u32>, additional: &[u32]) -> String {
    let mut ids: Vec<u32> = primary
        .into_iter()
        .chain(additional.iter().copied())
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids.iter()
        .filter_map(|id| catalog::type_liabilities().get(*id))
        .map(|liability| liability.name)
        .collect::<Vec<_>>()
        .join(", ")
}

fn party(source: &dian::parties::Party, liabilities: String) -> Party {
    let colombian = source.is_colombian();
    let foreign = |name: &Option<String>| name.clone().unwrap_or_default();
    Party {
        name: source.name.clone(),
        identification_number: source.identification_number.clone(),
        dv: source.dv.clone(),
        regime: source.regime.name.to_owned(),
        liabilities,
        address: source.address.clone().unwrap_or_default(),
        municipality: if colombian {
            source.location.municipality.name.to_owned()
        } else {
            foreign(&source.foreign_municipality_name)
        },
        department: if colombian {
            source.location.department.name.to_owned()
        } else {
            foreign(&source.foreign_state_name)
        },
        country: source.country.name.to_owned(),
        colombian,
        phone: source.phone.clone().unwrap_or_default(),
        email: source.email.clone().unwrap_or_default(),
    }
}

fn counterparty(customer: &Customer) -> Party {
    let source = customer.party();
    let additional: Vec<u32> = customer
        .type_liability_ids
        .iter()
        .flatten()
        .map(|identifier| identifier.0)
        .collect();
    let liabilities = if additional.is_empty() {
        source.liability.name.to_owned()
    } else {
        liability_names(
            customer.type_liability_id.map(|identifier| identifier.0),
            &additional,
        )
    };
    party(&source, liabilities)
}

fn issuer(
    header: &DocumentHeader,
    company: &Company,
    representation: &RepresentationRequest,
) -> Issuer {
    let source = company.party();
    let establishment = header
        .establishment_municipality
        .and_then(|identifier| catalog::municipalities().get(identifier.0));
    let department = establishment
        .and_then(|municipality| catalog::departments().get(municipality.department_id));
    Issuer {
        company: party(&source, source.liability.name.to_owned()),
        establishment: Establishment {
            name: text(header.establishment_name.as_ref()),
            address: text(header.establishment_address.as_ref()),
            municipality: establishment.map(|municipality| municipality.name.to_owned()),
            department: department.map(|department| department.name.to_owned()),
            phone: text(header.establishment_phone.as_ref()),
            email: text(header.establishment_email.as_ref()),
        },
        economic_activity: text(header.actividadeconomica.as_ref()),
        vat_responsibility: text(representation.ivaresponsable.as_ref()),
        identification_type: text(representation.nombretipodocid.as_ref()),
        ica_rate: text(representation.tarifaica.as_ref()),
        special_economic_zone: text(representation.seze.as_ref()),
    }
}

fn tax_name(tax: &TaxTotal) -> String {
    tax.tax_name
        .as_ref()
        .filter(|name| !name.as_str().is_empty())
        .map_or_else(
            || {
                catalog::taxes()
                    .get(tax.tax_id.0)
                    .map_or("", |catalogued| catalogued.name)
                    .to_owned()
            },
            |name| name.0.clone(),
        )
}

fn subtotal(tax: &TaxTotal) -> TaxSubtotal {
    TaxSubtotal {
        tax_id: tax.tax_id.0,
        name: tax_name(tax),
        taxable_amount: tax.taxable_amount.unwrap_or_default(),
        percent: tax.percent,
        per_unit_amount: tax.per_unit_amount,
        base_unit_measure: tax.base_unit_measure,
        tax_amount: tax.tax_amount,
    }
}

fn line(source: &InvoiceLine, annotations: Option<&LineAnnotations>) -> Line {
    let annotation =
        |field: fn(&LineAnnotations) -> Option<&Text>| text(annotations.and_then(field));
    Line {
        code: source.code.0.clone(),
        description: source.description.0.clone(),
        notes: text(source.notes.as_ref()),
        quantity: source.invoiced_quantity,
        unit_measure: catalog::unit_measures()
            .get(source.unit_measure_id.0)
            .map_or("", |unit| unit.name)
            .to_owned(),
        line_extension_amount: source.line_extension_amount,
        price_amount: source.price_amount,
        taxes: source
            .tax_totals
            .iter()
            .map(|tax| LineTax {
                tax_id: tax.tax_id.0,
                name: tax_name(tax),
                percent: tax.percent,
                taxable_amount: tax.taxable_amount.unwrap_or_default(),
                tax_amount: tax.tax_amount,
            })
            .collect(),
        allowance_charges: source
            .allowance_charges
            .iter()
            .map(|charge| LineAllowanceCharge {
                charge_indicator: charge.charge_indicator.0,
                reason: text(charge.allowance_charge_reason.as_ref()),
                amount: charge.amount.unwrap_or_default(),
                base_amount: charge.base_amount.unwrap_or_default(),
            })
            .collect(),
        lot_code: annotation(|line| line.lot_code.as_ref()),
        due_date: annotation(|line| line.date_of_due.as_ref()),
        purchase_order_number: annotation(|line| line.purchase_order_number.as_ref()),
    }
}

fn totals(source: &LegalMonetaryTotals) -> MonetaryTotals {
    MonetaryTotals {
        line_extension_amount: source.line_extension_amount,
        allowance_total_amount: source.allowance_total_amount,
        charge_total_amount: source.charge_total_amount,
        payable_amount: source.payable_amount,
    }
}

fn kind(type_document_id: u32) -> DocumentKind {
    match type_document_id {
        CONTINGENCY_INVOICE => DocumentKind::ContingencyInvoice,
        CREDIT_NOTE => DocumentKind::CreditNote,
        DEBIT_NOTE => DocumentKind::DebitNote,
        SUPPORT_DOCUMENT => DocumentKind::SupportDocument,
        SUPPORT_DOCUMENT_ADJUSTMENT => DocumentKind::SupportDocumentAdjustment,
        POINT_OF_SALE => DocumentKind::PointOfSale,
        EQUIVALENT_DEBIT_NOTE => DocumentKind::EquivalentDebitNote,
        EQUIVALENT_CREDIT_NOTE => DocumentKind::EquivalentCreditNote,
        _ => DocumentKind::Invoice,
    }
}

fn reference(source: Option<&BillingReference>) -> Option<DocumentReference> {
    source.map(|reference| DocumentReference {
        number: reference.number.0.clone(),
        unique_code: reference.uuid.0.clone(),
        issue_date: Some(reference.issue_date.0.clone()),
    })
}

fn document(
    header: &DocumentHeader,
    lines: &[InvoiceLine],
    monetary_totals: &LegalMonetaryTotals,
    context: &Context,
) -> PrintableDocument {
    let representation = context.representation;
    let moment = header.moment(context.today);
    PrintableDocument {
        kind: kind(header.type_document_id.0),
        template: context.template,
        prefix: context.resolution.prefix.clone(),
        number: header.number.0.clone(),
        date: moment.date.to_owned(),
        time: moment.time.to_owned(),
        issuer: issuer(header, context.company, representation),
        counterparty: counterparty(&header.counterparty),
        payment_forms: header
            .payment_form
            .or_default()
            .iter()
            .map(|form| PaymentForm {
                form: catalog::payment_forms()
                    .get(form.payment_form_id.0)
                    .map_or("", |code| code.name)
                    .to_owned(),
                method: catalog::payment_methods()
                    .get(form.payment_method_id.0)
                    .map_or("", |code| code.name)
                    .to_owned(),
                duration_measure: text(form.duration_measure.as_ref()),
                due_date: text(form.payment_due_date.as_ref()),
            })
            .collect(),
        lines: lines
            .iter()
            .enumerate()
            .map(|(index, source)| line(source, representation.invoice_lines.get(index)))
            .collect(),
        taxes: header.tax_totals.iter().map(subtotal).collect(),
        withholdings: header.with_holding_tax_total.iter().map(subtotal).collect(),
        allowance_charges: header
            .allowance_charges
            .iter()
            .map(|charge| AllowanceCharge {
                charge_indicator: charge.charge_indicator.0,
                reason: text(charge.allowance_charge_reason.as_ref()),
                amount: charge.amount.unwrap_or_default(),
                base_amount: charge.base_amount,
            })
            .collect(),
        totals: totals(monetary_totals),
        previous_balance: representation.previous_balance,
        order_reference: header.order_reference.as_ref().map(|order| OrderReference {
            id: text(order.id_order.as_ref()),
            issue_date: text(order.issue_date_order.as_ref()),
        }),
        unique_code: context.stamped.code.clone(),
        qr_text: context.stamped.qr.clone(),
        resolution: Some(context.resolution.clone()),
        notes: text(header.notes.as_ref()),
        head_note: text(representation.head_note.as_ref()),
        foot_note: text(representation.foot_note.as_ref()),
        seller_name: text(
            representation
                .seller
                .as_ref()
                .and_then(|seller| seller.name.as_ref()),
        ),
        currency: header
            .foreign_currency()
            .map(|currency| currency.name.to_owned()),
        account_number: text(representation.number_account.as_ref()),
        bank_accounts: representation
            .bank_accounts
            .iter()
            .map(|account| BankAccount {
                description: account.description.0.clone(),
                number: account.number.0.clone(),
            })
            .collect(),
        payment_confirmation: representation
            .disable_confirmation_text
            .is_some_and(|disabled| !disabled.0),
        ..PrintableDocument::default()
    }
}

fn catalog_name(
    rows: &'static catalog::Catalog<catalog::Code>,
    id: Option<Identifier>,
) -> Option<String> {
    id.and_then(|identifier| rows.get(identifier.0))
        .map(|row| row.name.to_owned())
}

fn health_user(
    user: &dian::health::HealthUser,
    annotations: Option<&HealthUserAnnotations>,
) -> HealthUser {
    let annotated =
        |field: fn(&HealthUserAnnotations) -> Option<&Text>| text(annotations.and_then(field));
    let paid = |field: fn(&HealthUserAnnotations) -> Option<Amount>| {
        annotations.and_then(field).unwrap_or_default()
    };
    HealthUser {
        provider_code: text(user.provider_code.as_ref()).unwrap_or_default(),
        identification_number: annotated(|user| user.identification_number.as_ref()),
        first_name: annotated(|user| user.first_name.as_ref()),
        middle_name: annotated(|user| user.middle_name.as_ref()),
        surname: annotated(|user| user.surname.as_ref()),
        second_surname: annotated(|user| user.second_surname.as_ref()),
        identification_type: catalog_name(
            catalog::health_type_document_identifications(),
            annotations.and_then(|user| user.health_type_document_identification_id),
        ),
        contracting_payment_method: catalog_name(
            catalog::health_contracting_payment_methods(),
            user.health_contracting_payment_method_id,
        )
        .unwrap_or_default(),
        contract_number: text(user.contract_number.as_ref()).unwrap_or_default(),
        coverage: catalog_name(catalog::health_coverages(), user.health_coverage_id)
            .unwrap_or_default(),
        authorization_numbers: annotated(|user| user.autorization_numbers.as_ref())
            .unwrap_or_default(),
        mipres: annotated(|user| user.mipres.as_ref()).unwrap_or_default(),
        mipres_delivery: annotated(|user| user.mipres_delivery.as_ref()).unwrap_or_default(),
        policy_number: text(user.policy_number.as_ref()).unwrap_or_default(),
        co_payment: paid(|user| user.co_payment),
        moderating_fee: paid(|user| user.moderating_fee),
        shared_payment: paid(|user| user.shared_payment),
        advance_payment: paid(|user| user.advance_payment),
    }
}

fn health(
    fields: Option<&HealthFields>,
    annotations: Option<&HealthAnnotations>,
) -> Option<HealthSector> {
    let fields = fields?;
    let users = annotations.map_or(&[][..], |health| health.users_info.as_slice());
    Some(HealthSector {
        period_start_date: text(fields.invoice_period_start_date.as_ref()),
        period_end_date: text(fields.invoice_period_end_date.as_ref()),
        print_users: annotations.is_some_and(|health| health.print_users_info_to_pdf.0),
        users: fields
            .users_info
            .iter()
            .enumerate()
            .map(|(index, user)| health_user(user, users.get(index)))
            .collect(),
    })
}

#[must_use]
pub fn invoice(request: &InvoiceRequest, context: &Context) -> PrintableDocument {
    let terms = &request.deliveryterms;
    let supplement = request.k_supplement.as_ref();
    let declared = numeric(supplement.and_then(|supplement| supplement.conversion_factor.as_ref()));
    let traded = [
        &terms.special_terms,
        &terms.loss_risk_responsibility_code,
        &terms.loss_risk,
    ]
    .into_iter()
    .any(Option::is_some);
    let document = document(
        &request.header,
        &request.invoice_lines,
        &request.legal_monetary_totals,
        context,
    );
    PrintableDocument {
        point_of_sale: (document.kind == DocumentKind::PointOfSale)
            .then(|| point_of_sale::point_of_sale(request)),
        health: health(
            request.health_fields.as_ref(),
            context.representation.health_fields.as_ref(),
        ),
        export: traded.then(|| Export {
            loss_risk_responsibility_code: text(terms.loss_risk_responsibility_code.as_ref()),
            loss_risk: text(terms.loss_risk.as_ref()),
            exchange_rate: declared.unwrap_or(Amount::whole(1)),
            declared_exchange_rate: declared,
            calculation_rate: numeric(request.header.calculationrate.as_ref()),
            calculation_rate_date: text(request.header.calculationratedate.as_ref()),
            destination: text(supplement.and_then(|supplement| supplement.destination.as_ref())),
            currency: supplement
                .and_then(|supplement| supplement.currency.as_ref())
                .and_then(|code| {
                    catalog::type_currencies()
                        .iter()
                        .find(|currency| currency.code.contains(code.as_str()))
                        .map(|currency| currency.name.to_owned())
                }),
        }),
        ..document
    }
}

#[must_use]
pub fn credit_note(request: &CreditNoteRequest, context: &Context) -> PrintableDocument {
    PrintableDocument {
        billing_reference: reference(request.adjustment.billing_reference.as_ref()),
        health: health(
            request.adjustment.health_fields.as_ref(),
            context.representation.health_fields.as_ref(),
        ),
        ..document(
            &request.header,
            &request.credit_note_lines,
            &request.legal_monetary_totals,
            context,
        )
    }
}

#[must_use]
pub fn debit_note(request: &DebitNoteRequest, context: &Context) -> PrintableDocument {
    PrintableDocument {
        billing_reference: reference(request.adjustment.billing_reference.as_ref()),
        health: health(
            request.adjustment.health_fields.as_ref(),
            context.representation.health_fields.as_ref(),
        ),
        ..document(
            &request.header,
            &request.debit_note_lines,
            &request.requested_monetary_totals,
            context,
        )
    }
}
