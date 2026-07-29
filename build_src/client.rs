use quote::quote;

pub fn generate_client() -> proc_macro2::TokenStream {
    let client = client();
    let impls = impls();

    quote! {
        #client

        use futures_util::TryStreamExt;
        impl Client {
            #impls
        }

        impl std::ops::Deref for Client {
            type Target = pale::Client;
            fn deref(&self) -> &Self::Target {
                &self.0
            }
        }
    }
}

fn client() -> proc_macro2::TokenStream {
    quote! {
        #[derive(Debug, Clone)]
        pub struct Client(pub(crate) pale::Client);
    }
}

fn impls() -> proc_macro2::TokenStream {
    quote! {
        /// Returns the underlying [`pale::Client`] that this holds.\
        /// You can use this or the deref operation:
        /// ```ignore
        /// # use pale::{Client, ClientConfig};
        /// # let client = Client::new("ws://example.com", ClientConfig::default()).await?;
        /// if *client.is_connected() {
        ///     // ...
        /// }
        /// ```
        pub async fn inner(&self) -> &pale::Client {
            &self.0
        }

        /// Creates a new [`Client`](pale::Client) and connects to the supplied `uri`.
        pub async fn new<U>(uri: U, config: pale::ClientConfig) -> pale::Result<Self>
            where
                U: AsRef<str>
        {
            Ok(Self(pale::Client::new(uri, config).await?))
        }

        /// Creates a new [`Client`](pale::Client) without connecting to the socket.
        pub fn new_without_connection<U>(uri: U, config: pale::ClientConfig) -> pale::Result<Self>
            where
                U: AsRef<str>
        {
            Ok(Self(pale::Client::new_without_connection(uri, config)?))
        }

        /// Returns a [`Stream`](tokio_stream::Stream) where a message of type [`Client`](pale::Client) will be sent upon each successful reconnection.
        pub fn on_reconnect(&self) ->
            impl tokio_stream::Stream<
                Item = std::result::Result<Self, tokio_stream::wrappers::errors::BroadcastStreamRecvError>
            >
        {
            tokio_stream::wrappers::BroadcastStream::new(self.0.on_reconnect()).map_ok(Self)
        }

        /// Returns a [`Stream`](tokio_stream::Stream) where a message of type [`Client`](pale::Client) will be sent upon disconnect.
        pub fn on_disconnect(&self) ->
            impl tokio_stream::Stream<
                Item = std::result::Result<Self, tokio_stream::wrappers::errors::BroadcastStreamRecvError>
            >
        {
            tokio_stream::wrappers::BroadcastStream::new(self.0.on_disconnect()).map_ok(Self)
        }
    }
}
