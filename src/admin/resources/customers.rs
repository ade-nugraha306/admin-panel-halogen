use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::Customer;
use crate::policies::CustomerPolicy;

#[halogen::resource(model = Customer, policy = CustomerPolicy, record_title_attribute = Customer::name)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required(),
            TextInput::new(Customer::phone),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((
            TextColumn::new(Customer::id).label("ID").sortable(),
            TextColumn::new(Customer::name).sortable().searchable(),
            TextColumn::new(Customer::phone).sortable().searchable(),
            TextColumn::new(Customer::created_at)
                .date_time()
                .sortable()
                .toggleable(),
            TextColumn::new(Customer::updated_at)
                .date_time()
                .sortable()
                .toggleable(),
        ))
    }
}
