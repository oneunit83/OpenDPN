

use jni::objects::{JByteArray, JObject, JValue};
use jni::sys::{jbyteArray, jbyte};
use jni::JNIEnv;
use anyhow::{Result, anyhow};

pub struct AndroidKeystore;

impl AndroidKeystore {
    /// Вызывает Kotlin-метод KeystoreHelper.encrypt, возвращает (iv, ciphertext)
    pub fn encrypt(env: &JNIEnv, data: &[u8]) -> Result<(Vec<u8>, Vec<u8>)> {
        let input_array = env.byte_array_from_slice(data)?;
        let result = env.call_static_method(
            "com/opendpn/app/KeystoreHelper",
            "encrypt",
            "([B)[B", // возвращает byte[]? Но нам нужно два массива. Упростим: Kotlin вернет JSON строку
            &[JValue::Object(input_array.into())],
        )?;
        // В реальности лучше сделать два метода: encrypt возвращает JSON с iv и ciphertext
        // Здесь заглушка
        Err(anyhow!("Use encrypt_json method instead"))
    }

    pub fn encrypt_json(env: &JNIEnv, data: &[u8]) -> Result<String> {
        let input_array = env.byte_array_from_slice(data)?;
        let result = env.call_static_method(
            "com/opendpn/app/KeystoreHelper",
            "encryptToJson",
            "([B)Ljava/lang/String;",
            &[JValue::Object(input_array.into())],
        )?;
        let jstr = JObject::from(result.l()?);
        let java_str = env.get_string(jstr.into())?;
        Ok(java_str.into())
    }

    pub fn decrypt_json(env: &JNIEnv, json: &str) -> Result<Vec<u8>> {
        let input_str = env.new_string(json)?;
        let result = env.call_static_method(
            "com/opendpn/app/KeystoreHelper",
            "decryptFromJson",
            "(Ljava/lang/String;)[B",
            &[JValue::Object(input_str.into())],
        )?;
        let byte_array = JByteArray::from(result.l()?);
        let bytes = env.convert_byte_array(byte_array)?;
        Ok(bytes)
    }
}


